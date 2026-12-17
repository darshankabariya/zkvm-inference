# SPEC-0005. The integer Llama 3 (text)

Status: **Draft**, 11 Dec 2026. Not reviewed. It makes no security claim.

This document defines one integer forward pass for text models of Llama 3's architecture, precisely enough
that independent implementations give the same integers. It is to Llama 3.2 1B and Llama 3.1 8B what
`SPEC-0004` is to Gemma 3 270M: the "integer forward pass" that `SPEC-0001` refers to, with the list of
matrix products of a request and their bounds. It was written in milestone M30 of roadmap item 23
(`plan/ROADMAP.md`), before the implementations. What was measured with it is in
`research/runs/M30-llama3.md` (Llama 3.2 1B) and `research/runs/M31-llama3-8b.md` (Llama 3.1 8B).

It is a third specification, not a change to the others: `SPEC-0003` and `SPEC-0004`, their semantics
identifiers and their weights files stay as they are. It follows `SPEC-0004` wherever Llama 3 and Gemma 3
agree, and where a step is the step of `SPEC-0003` or `SPEC-0004` this document says so and does not repeat
it; a reader needs all three.

Sections 3 to 7 are the definition. Sections 8 to 13 explain and are not needed to implement it.

## 1. Scope

The models that this specification is run on, Llama 3.2 1B and Llama 3.1 8B, are Meta's, released under
Meta's Llama 3.2 and Llama 3.1 Community License Agreements, with Meta's Acceptable Use Policy for each (the
files `LICENSE.txt` and `USE_POLICY.md` of `meta-llama/Llama-3.2-1B` at revision `4e20de36`, and `LICENSE` and
`USE_POLICY.md` of `meta-llama/Llama-3.1-8B` at revision `d04e592b`, on Hugging Face). Meta's repositories
hand their files out to an account that accepted the licence; `scripts/m30-setup.sh` (with `8b`, for Llama
3.1 8B) downloads them with the login of whoever runs it, who is bound by the licence.
Nothing of the models is part of this specification or of this repository. This paragraph is informative.

- **In:** the forward pass from token ids to logits, the arg-max rule, the weights file byte for byte, the
  model commitment, the semantics identifier, and the list of matrix products with their bounds.
- **Out:** how well the integer model follows the floating-point model (section 10 defines the measure;
  the figures are in the run record), tokenisation (the forward pass starts from token ids, and the
  beginning-of-text token is one of them: section 4.12), sampling, and everything about proofs. The order
  and number of the hints of `SPEC-0002`'s check are not specified: no program of build A checks this
  semantics, and build B proves its products by its own arguments (`docs/07-stage4-build-b.md`).
- **The model is the weights file.** Any file that passes the validity rules of section 5.3 defines a
  model, and the forward pass is defined for it without exception: no input makes an operation overflow
  (section 9) or leaves a result undefined. The converter of section 8 is one way to make such a file.

## 2. Identifiers

| | |
|---|---|
| Semantics identifier | the ASCII string `intllama3-v1`. It names sections 3 to 5 of this document. A change to any integer they produce needs a new identifier |
| File magic and version | `INTLLM3` followed by a zero byte; version 1 (section 5.1). The magic names the architecture: a reader tells a file of this specification from one of `SPEC-0003` (`INTGPT2`) or `SPEC-0004` (`INTGEM3`) by its first eight bytes |
| Model commitment | SHA-256 of the weights file (section 6) |

Implementations in this repository:

| Implementation | Where | Role |
|---|---|---|
| NumPy | `convert/intgpt2/llama3/forward.py` | reference; int64 and int32 arrays |
| Rust | `crates/llama3` | `no_std`, no floating point; build B's witness of the rotated template is held to it stage by stage. A crate of its own beside `crates/model` and `crates/gemma3`, from which it takes the shared primitives, RMSNorm and the rotation unchanged |
| plain Python integers | `convert/intgpt2/llama3/refint.py` | test oracle for small models: arbitrary precision, so it would expose an overflow in the other two |

## 3. Types, notation and constants

All values are integers and all arithmetic is exact. Nothing is computed in floating point. Section 9
shows that every intermediate value fits a signed 64-bit integer; operands and results of the matrix
products fit signed 32 bits.

Notation is that of `SPEC-0003`, section 3: `floor(a / b)`, `a >> s`, `clamp(x, lo, hi)`, indices from 0,
matrices stored row after row, and "in units of 2^-k" as explanation only. `clamp(x, ±m)` is short for
`clamp(x, -m, m)`.

Configuration, read from the header of the weights file (section 5.1):

| Symbol | Header field | Llama 3.2 1B | Llama 3.1 8B |
|---|---|---|---|
| `L` | `n_layer`, number of blocks | 16 | 32 |
| `H` | `n_head`, query heads per block | 32 | 32 |
| `G` | `n_kv_head`, key-value heads per block; it divides `H`, and query head `h` reads the keys and values of head `floor(h / (H / G))` | 8 | 8 |
| `d_head` | `d_head`, entries of a query, key or value of one head; even | 64 | 128 |
| `d` | `n_embd`, width of the residual stream | 2,048 | 4,096 |
| `T_max` | `n_ctx`, number of positions the file has rotation tables for | 1,024 (the float model allows 131,072; the converter writes the tables of the first 1,024) | 1,024, as the other |
| `V` | `vocab`, number of token ids | 128,256 | 128,256 |
| `F` | `d_mlp`, width of the MLP hidden layer | 8,192 | 14,336 |
| `TIED` | `tied`: 1 if the embedding reads the output head's matrix, 0 if it has its own | 1 | 0 |
| `d_att` | `H * d_head`, width of the attention output | 2,048 | 4,096 |
| `R1` | `(H + 2 G) * d_head`, results per position of product 1 | 3,072 | 6,144 |

The values of the last two columns are those of the models' own `config.json` files
(`research/evidence/llama3-findings.md`); nothing in sections 3 to 7 depends on them.

Constants of the scheme. Those marked "as SPEC-0003" or "as SPEC-0004" have the name and value they have
there.

| Name | Value | Meaning |
|---|---|---|
| `RES_MAX` | 2^24 - 1 | residual values stay in [-RES_MAX, RES_MAX]; as SPEC-0003. Their unit is the file's (section 8). Every input of an RMSNorm is a residual value |
| `SHIFT_CAP` | 30 | largest shift of `Quantise`; as SPEC-0003 |
| `V_MAX` | 2^14 - 1 | bound of a value entry; as SPEC-0003 |
| `ACT_IN_MAX` | 2^24 | bound of an input of the activation (units of 2^-10); `GELU_IN_MAX` of SPEC-0003 |
| `UP_MAX` | 2^24 - 1 | bound of the second factor of the MLP's product of two values (units of 2^-12); as SPEC-0004 |
| `A(n)` | 2^b - 1, with `b` the largest integer in 1..14 such that n * 128 * (2^b - 1) <= 2^31 - 1 | bound of an activation that enters a linear layer with `n` inputs; as SPEC-0003. `A(2048)` = 8,191, `A(4096)` = 4,095, `A(8192)` = 2,047 and `A(14336)` = 1,023 |
| `QK` | 2^c - 1, with `c` the largest integer in 1..12 such that d_head * (2^c - 1)^2 <= 2^31 - 1 | bound of a query or key entry, before and after the rotation; as SPEC-0003. For `d_head` = 64 and 128: 4,095 |

Units, for orientation: inside an RMSNorm the normalised value 2^-24, the gains 2^-16 and the output
2^-20, as SPEC-0004; rotation tables 2^-20; attention logits 2^-10; attention weights 2^-16; activation
input 2^-10 and output 2^-16; the MLP's hidden values 2^-16; logits 2^-16. The residual stream, queries,
keys and values have units chosen by whoever made the file (section 8); the forward pass does not need to
know them.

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

`x[t]` is the residual stream of position `t`: `d` integers. The additions are clamped as written in 4.7
and 4.9. An implementation may order the positions as it likes, or process some positions before others
are known, as long as it computes these values (see 4.12).

### 4.1 Primitives

`rshr`, `bitlen` and `isqrt` are those of `SPEC-0003`, section 4.1.

### 4.2 Embedding

For position `t` holding token `k = tok[t]`, and `j` in `0..d-1`:

```
x[t][j] = clamp( rshr( E[k][j] * EMB_M[k] * EMB_C[j], EMB_K ) + EMB_B[j], ±RES_MAX )
```

with `E` the int8 matrix `HEAD_W` if `TIED` = 1 (Llama 3.2 1B ties the two) and `EMB_W` if `TIED` = 0. It is
`SPEC-0004`'s embedding with the clamp of this document. There is no table of positions: the position
enters in 4.6.

### 4.3 RMSNorm

`RN(x, G, eps)` is that of `SPEC-0004`, section 4.3, unchanged; here `n` is always `d` and the inputs are
residual values, within `RES_MAX`. A gain stands for the float model's `w` (Llama 3 has no offset of one).

### 4.4 Quantise

`Quantise(o, b)` is that of `SPEC-0003`, section 4.4.

### 4.5 Linear layer

`Linear(a, s; W, M, K)` is that of `SPEC-0004`, section 4.5: the linear layer of `SPEC-0003` without the
bias.

### 4.6 Rotation

`Rot(o, t)` is `SPEC-0004`'s `Rot(o, t, c)` with one pair of tables, `ROT_COS` and `ROT_SIN`, for every
block. With `half = d_head / 2`, and for `i` in `0..half-1`:

```
C = ROT_COS[t][i]        S = ROT_SIN[t][i]
out[i]        = o[i]        * C  -  o[half + i] * S
out[half + i] = o[half + i] * C  +  o[i]        * S
```

The tables are in units of 2^-20, so `out` is `o` rotated, in units 2^-20 finer than those of `o`;
nothing is shifted here. Llama 3's rule for the angles (its scaling of the long wavelengths) is the
converter's (section 8); the forward pass reads the tables.

### 4.7 Attention

`Attention_l` for position `t`. Query head `h` owns the entries `h * d_head .. (h + 1) * d_head - 1` of a
query row, and key-value head `g` those of a key or value row.

```
1. (a, s) = Quantise( RN(x[t], N1_G, N1_EPS), bits of A(d) )
2. r = Linear(a, s; ATTN_W, ATTN_M, ATTN_K)                                  product 1; R1 outputs
3. qr[j]   = clamp(r[j],                      ±QK   )        for j in 0..H*d_head-1
   kr[j]   = clamp(r[H*d_head + j],           ±QK   )        for j in 0..G*d_head-1
   v[t][j] = clamp(r[(H + G)*d_head + j],     ±V_MAX)        for j in 0..G*d_head-1
4. for every query head h:
     q_h[t][e] = clamp( rshr( Rot( qr_h, t )[e], Q_SHIFT[h] ), ±QK )
   for every key-value head g:
     k_g[t][e] = clamp( rshr( Rot( kr_g, t )[e], K_SHIFT[g] ), ±QK )
5. for every query head h, with g = floor(h / (H / G)), and j running over the positions 0..t:
     S[j]  = sum_e q_h[t][e] * k_g[j][e]                                     product 2
     z[j]  = rshr( S[j] * SCORE_M[h], SCORE_K[h] )                           attention logit, units of 2^-10
     zmax  = max_j z[j]
     e[j]  = EXP[zmax - z[j]]  if zmax - z[j] < n_exp,  else 0
     inv   = floor( 2^62 / sum_j e[j] )
     p[j]  = floor( e[j] * inv / 2^46 )
     o_h[e] = sum_j p[j] * v_g[j][e]                                         product 3
6. (a, s) = Quantise( o, bits of A(d_att) )               o: the d_att entries of all query heads
7. r = Linear(a, s; PROJ_W, PROJ_M, PROJ_K)                                  product 4; d outputs
8. x[t][j] = clamp( x[t][j] + r[j], ±RES_MAX )
```

- It is `SPEC-0004`'s 4.7 without three of its steps: no norm on the queries and keys (step 4 rotates the
  clamped outputs of product 1), no window (every block looks at `0..t`), and no norm after the half block
  (step 8 adds the projection's output, as `SPEC-0003`, section 4.6, adds it, without a bias).
- Step 5 is `SPEC-0003`'s attention weights (section 4.6 there), with a key-value head shared by `H / G`
  query heads.
- "bits of A(n)" is the `b` in the definition of `A(n)`. The weights of a row sum to at most 2^16.

### 4.8 SiLU

For `g` with `|g| <= ACT_IN_MAX`, in units of 2^-10, and `half = n_silu / 2`:

```
Silu(g) = 0                    if g < -half
          g * 2^6              if g >= half
          SILU[g + half]       otherwise
```

The result is in units of 2^-16. It is `SPEC-0003`'s rule for GELU (section 4.7 there) with the table
`SILU` of this file: outside the table the function is 0 below and the identity above.

### 4.9 MLP

`Mlp_l` for position `t`:

```
1. (a, s) = Quantise( RN(x[t], N2_G, N2_EPS), bits of A(d) )
2. r = Linear(a, s; FC_W, FC_M, FC_K)                                        product 5; 2F outputs
3. g[i]   = clamp( r[i],     ±ACT_IN_MAX )
   up[i]  = clamp( r[F + i], ±UP_MAX )
   hid[i] = rshr( Silu(g[i]) * up[i], 12 )                for i in 0..F-1
4. (a, s) = Quantise( hid, bits of A(F) )
5. r = Linear(a, s; MPROJ_W, MPROJ_M, MPROJ_K)                               product 6; d outputs
6. x[t][j] = clamp( x[t][j] + r[j], ±RES_MAX )
```

The first `F` rows of `FC_W` are the float model's gate matrix and the last `F` its up matrix on the same
input; the hidden value is the SiLU of the one times the other. It is `SPEC-0004`'s 4.9 with SiLU for GELU
and without the norm after the half block.

### 4.10 Output head

`SPEC-0004`, section 4.10, unchanged:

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

As `SPEC-0004`, section 4.12: `logit[t]` is a function of `tok[0..t]` alone, which is what `SPEC-0001`,
section 3, needs, and the tests check it by running a sequence in one piece and in several. The float
model was trained on sequences that start with its beginning-of-text token (`<|begin_of_text|>`, id
128,000), and its tokenizer puts that token first. The forward pass does not require it: whoever makes a
request puts it there, and a claim says so by listing it (`tests/requests/llama3*-*.txt` start with it).

## 5. The weights file

All integers are little-endian. The file is a header of 64 bytes, then every int32 array, then every int8
matrix. There is no padding and nothing after the last matrix.

### 5.1 Header

| Offset | Bytes | Field | Rule (5.3) |
|---|---|---|---|
| 0 | 8 | magic: the bytes `49 4E 54 4C 4C 4D 33 00` (`INTLLM3`, then zero) | exactly these |
| 8 | 4 | `version`, uint32 | 1 |
| 12 | 4 | `n_layer` | 1 to 256 |
| 16 | 4 | `n_head` | 1 to 256 |
| 20 | 4 | `n_kv_head` | 1 to `n_head`, a divisor of `n_head` |
| 24 | 4 | `d_head` | 2 to 1,024, even, with `n_head * d_head` at most 16,384 |
| 28 | 4 | `n_embd` | 1 to 16,384 |
| 32 | 4 | `n_ctx` | 1 to 2^20 |
| 36 | 4 | `vocab` | 1 to 2^24 |
| 40 | 4 | `d_mlp` | 1 to 65,536 |
| 44 | 4 | `tied` | 0 or 1 |
| 48 | 4 | `n_exp`, entries of the exp table | 1 to 2^20 |
| 52 | 4 | `n_silu`, entries of the SiLU table | 2 to 2^20, even |
| 56 | 8 | reserved | all zero |

The header has `SPEC-0004`'s fields at `SPEC-0004`'s offsets, with `tied` where `SPEC-0004` has the window and
`n_silu` where it has `n_gelu`.

### 5.2 Body

int32 arrays, in this order, starting at offset 64:

| Array | Entries | Used in |
|---|---|---|
| `EXP` | `n_exp` | 4.7 |
| `SILU` | `n_silu` | 4.8 |
| `ROT_COS`, `ROT_SIN` | `n_ctx * d_head / 2` each, one row of `d_head / 2` per position | 4.6 |
| then, for each block `l = 0 .. L-1`: | | |
| `N1_EPS`, `N1_G` | 1, `d` | 4.7 |
| `ATTN_K`, `ATTN_M` | 1, `R1` | 4.7 |
| `Q_SHIFT`, `K_SHIFT` | `H`, `G` | 4.7 |
| `SCORE_M`, `SCORE_K` | `H` each | 4.7 |
| `PROJ_K`, `PROJ_M` | 1, `d` | 4.7 |
| `N2_EPS`, `N2_G` | 1, `d` | 4.9 |
| `FC_K`, `FC_M` | 1, `2F` | 4.9 |
| `MPROJ_K`, `MPROJ_M` | 1, `d` | 4.9 |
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
| `FC_W` | `2F` x `d`: rows `0..F-1` give the SiLU inputs, rows `F..2F-1` the second factors | product 5 |
| `MPROJ_W` | `d` x `F` | product 6 |
| then, once: | | |
| `HEAD_W` | `V` x `d`, one row per token id | product 7, and 4.2 if `TIED` = 1 |
| `EMB_W`, only if `TIED` = 0 | `V` x `d`, one row per token id | 4.2 |

So the file has `64 + 4 * N32 + N8` bytes, with

```
N32 = n_exp + n_silu + n_ctx * d_head
      + L * (R1 + 2 F + 4 d + 3 H + G + 6)
      + 3 d + 2 V + 3
N8  = L * (R1 * d + d * d_att + 3 d F) + (2 - TIED) * V d
```

For Llama 3.2 1B with the tables of section 8 and `n_ctx` = 1,024 that is 1,239,057,356 bytes, and for
Llama 3.1 8B 8,038,383,436 bytes (derived, `python3 -I model/m31_llama3_8b.py`, which holds each to the file
its milestone made: M30's and M31's).

### 5.3 Validity rules

A file is valid, and defines a model, if and only if:

1. it starts with the magic, and the header fields satisfy the rules in the table of 5.1;
2. its length is exactly the one computed in 5.2;
3. `EXP[0] = 2^30` and `0 <= EXP[u] <= 2^30` for every `u`;
4. every entry of the two rotation tables is between -2^20 and 2^20;
5. every `N1_EPS`, `N2_EPS` and `NF_EPS` is at least 1;
6. `ATTN_K`, `PROJ_K`, `FC_K`, `MPROJ_K` of every block and `HEAD_K` are between 31 and 62;
7. every `SCORE_K`, `Q_SHIFT`, `K_SHIFT` and `EMB_K` are between 1 and 62;
8. every entry of `EMB_M` and `EMB_C` is larger than -2^24 and smaller than 2^24.

Everything else may hold any value of its type: every multiplier, gain, `EMB_B` and `SILU` entry any
int32, every matrix entry any int8, -128 included. An implementation must reject an invalid file.

## 6. Model commitment

As `SPEC-0003`, section 6: the SHA-256 digest of the whole weights file, header included (`plan/DECISIONS.md`,
D-009). Since the header holds the configuration and the body the rotation tables, the commitment covers
them. Build B commits to the same file a second way, by its root `R` (`SPEC-0001`, section 10), whose
layout its template states.

## 7. The matrix products

The forward pass has seven kinds of matrix product, numbered as in section 4, and they are the seven
kinds of `SPEC-0004`, section 7.1, with other sizes. Everything else, namely the norms, the rotation,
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
absolute values of the terms, for every valid file and every input, as in `SPEC-0003`. The bounds of the
two models are derived by `python3 -I model/m30_llama3.py`.

## 8. How the converter makes a file (informative)

`convert/intgpt2/llama3/convert.py` turns the published weights, stored as bfloat16, into a weights file.
It uses floating point; the forward pass does not. A fault in it changes how well the integer model follows
the float model, not what the forward pass computes for the file it wrote.

- **Matrices, multipliers and shifts** as in `SPEC-0003`, section 8: one scale per row, never -128, `M[i] /
  2^K` for (unit of the input) x (scale of row `i`) / (unit of the output).
- **The residual stream's unit** is a power of two chosen per model, so that twice the largest magnitude
  seen on the calibration text fits `RES_MAX`. Llama 3 has no norm after a half block, so the residual
  stream holds the outputs of products 4 and 6 directly, in its own unit: `PROJ_M` and `MPROJ_M` turn the
  products into that unit.
- **Gains.** The float model's `w` in units of 2^-16. For the last norm the column factors of the head
  (below) are multiplied in.
- **Epsilon.** The float model's epsilon (10^-5) in the square of the residual stream's unit, at least 1.
- **Queries and keys.** A power-of-two unit per block and head, chosen so that twice the largest magnitude
  seen on the calibration text, before and after the rotation, fits `QK`; product 1's multipliers give
  them in that unit, and `Q_SHIFT` and `K_SHIFT` are 20, so the rotated values come back to it. Values get
  one unit per block within `V_MAX`. Calibration runs a float64 copy of the model (`floatmodel.py`) on
  `convert/calibration/`, tokenised for this model.
- **Scores.** `SCORE_M[h] / 2^SCORE_K[h]` turns a product of a query and a key into an attention logit in
  units of 2^-10, including the float model's factor `d_head^-0.5`.
- **Rotation tables.** `ROT_COS[t][i]` is the integer nearest to `2^20 * cos(t * w_i)` and `ROT_SIN` the
  same with the sine. `w_i` is Llama 3's frequency of pair `i`: from `f_i = theta^(-2i / d_head)`, with the
  wavelength `l_i = 2 pi / f_i`, the rule's `factor`, `low_freq_factor`, `high_freq_factor` and
  `original_max_position_embeddings` (`N`) of the model's `config.json`:

  ```
  w_i = f_i                                  if l_i < N / high_freq_factor
        f_i / factor                         if l_i > N / low_freq_factor
        (1 - u) f_i / factor + u f_i         otherwise, with u = (N / l_i - low_freq_factor) / (high_freq_factor - low_freq_factor)
  ```

  as `_compute_llama3_parameters` of `transformers` 5.24.0 computes it (`modeling_rope_utils.py`).
  Computed with decimal arithmetic at 60 digits (`tables.py`), so every machine writes the same tables.
  The float model computes its angles in float32; the tables here are those of the formula.
- **SwiGLU.** The first factor goes through the table `SILU`: `SILU[i]` is the integer nearest to
  `2^16 * silu((i - n_silu / 2) / 2^10)` with `silu(x) = x / (1 + e^-x)`, the activation named `silu` in
  the model's configuration, for `n_silu` = 32,768 inputs from -16 up to 16, computed with decimal arithmetic
  at 50 digits. Outside the table the nearest integers of the formula are those of the rule of 4.8: below
  -16 the magnitude of `2^16 * silu(x)` is under 0.12, and above 16, `2^16 x - 2^16 silu(x)` is under 0.12,
  so the rule and the formula agree on every input (`convert/tests/test_llama3.py`). The second factor is
  in units of 2^-12.
- **Head and embedding.** As in `SPEC-0003` and `SPEC-0004`: the stored head is the head's matrix with its
  mean row subtracted and each column divided by that column's largest magnitude; the column factors go
  into the gains of the last norm, and the mean row, which would add the same amount to every logit of a
  position, is left out of the logits. If the model ties the two (Llama 3.2 1B), the embedding reads that
  matrix: `EMB_M` and `EMB_C` undo the scaling in the residual stream's unit and `EMB_B` is the mean row.
  If not (Llama 3.1 8B), `EMB_W` is the embedding's own matrix stored the same way, with its own mean row
  and column factors, which `EMB_B`, `EMB_M` and `EMB_C` undo.
- **Tables** `EXP`: that of `SPEC-0003`, section 8, the same integers.

The converter is deterministic on one machine; across machines the calibration can differ in its last
bits, as for `SPEC-0003`. Whoever needs a particular model should take the commitment.

## 9. Why 64 bits are enough (informative)

`python3 -I model/m30_llama3.py` computes the largest magnitude that the values of each step can reach, for
every valid file and every input, from the constants of section 3, the limits of the header (5.1) and the
validity rules (5.3), and stops with an error if one does not fit. The steps that are those of `SPEC-0003`
(Quantise, the linear layer, scores, attention weights, the activation's rule) have its bounds. The steps
whose bounds differ:

| Step | Value | Largest magnitude | Because |
|---|---|---|---|
| 4.2 | `E[k][j] * EMB_M[k] * EMB_C[j]`, plus rounding | below 2^62 | as `SPEC-0003` |
| 4.3 | `sum_j x[j]^2` | below 2^63 | at most 16,384 terms, each at most (2^24 - 1)^2 |
| 4.3 | `ms` | below 2^49 | at most the largest `x[j]^2` plus `eps`, an int32; at least 1 |
| 4.3 | `x[j] * inv`, plus rounding | below 2^57 | `x[j]` is within 2^24, `inv` at most 2^32 |
| 4.3 | `m[j]` | below 2^31 | `x[j]^2 / ms < n`: at most 2^24 x sqrt(16,384) + 1 |
| 4.3 | `m[j] * G[j]`, plus rounding | below 2^62 | `G[j]` is an int32 |
| 4.3 | `o[j]` | below 2^42 | that product shifted by 20 |
| 4.6 | an entry of `Rot`, plus the rounding of 4.7, step 4 | below 2^34 | two products of an entry within `QK` and a table entry within 2^20 |
| 4.7, 4.9 | `x[t][j] + r[j]` | below 2^62 | a residual value plus a linear layer's output: `Y * M` is below 2^62 and the shift at least 1 |
| 4.9 | `Silu(g[i]) * up[i]`, plus rounding | below 2^55 | a SiLU value is an int32 or at most 2^30; `up[i]` is within 2^24 |

The rows were listed by hand from section 4: the script checks the arithmetic, not that the list is
complete. `tests/fixtures/llama3-synth-c.bin` fills every array with values over its whole valid range; the
NumPy implementation, the Rust implementation in a build with overflow checks, and the plain Python oracle
give the same logits for it.

## 10. The fidelity measure (informative)

As `SPEC-0004`, section 10: top-token agreement with the float model, teacher-forced, over every position
of the 20 prompts of `tests/prompts/prompts.json`, here tokenised with Llama 3's tokenizer and each started
with the beginning-of-text token (`tests/prompts/llama3.prompts.tokens.txt`; the two models share the
tokenizer). The float model is the published model run unchanged in PyTorch with `transformers`, its
bfloat16 weights widened to float32. Secondary figures compare the two models' own greedy replies:
matched leading tokens and reply positions holding the same token. Fidelity is reported, not required;
the figures of the models are over different token sequences of the same texts, and are not the
benchmark's figure. Programs: `convert/intgpt2/llama3/floatref.py` and `convert/intgpt2/fidelity.py`.

Measured: Llama 3.2 1B's integer model agrees with its float model at 1,025 of 1,058 positions, 96.88 %, its
lowest prompt 88.00 % (milestone M30, on the laptop); Llama 3.1 8B's at 1,037 of 1,058, 98.02 %, its lowest
prompt 94.00 % (milestone M31, on a rented machine's CPUs: the float model, 32 GB in float32, does not fit the
laptop). Counts measured, percentages derived by `fidelity.py`.

## 11. What comes from the model's files (informative)

Every size in section 3 is the shape of a tensor of the published weights files, and every other
property (the norms' epsilon, the rotation's base and Llama 3's rule, the activation, whether the head is
tied, that nothing caps the logits, the first token) is a field of the model's `config.json` or of its
tokenizer files. `research/evidence/llama3-findings.md` lists each with its source, the revision, and the
SHA-256 of the files. What the float model computes with them was read in `transformers` 5.24.0
(`models/llama/modeling_llama.py`, `modeling_rope_utils.py`), and the integer model is held to that
model by top token (section 10).

## 12. Tests (informative)

| What | Where |
|---|---|
| The tables: lengths, entries and digests of `SILU` and of the rotation tables of both models' rules; the rule of 4.8 against the formula outside the table | `convert/tests/test_llama3.py` |
| Three small synthetic models with every logit and the residual stream after each half block: one in the scheme's normal range, one that hits every clamp, one with every array random over its valid range; one ties its head and two do not | `tests/fixtures/llama3-synth-*`, written by `convert/intgpt2/llama3/synth.py` |
| The three implementations against the fixtures; a sequence in one piece and in several; invalid files | `convert/tests/test_llama3.py`, `crates/llama3/tests/model.rs` |
| The real models: the digests of every half block and of the logits of the prompts, NumPy against Rust | `scripts/m30-llama3.sh` and `research/runs/M30-llama3.md` |
| Build B's witness of the rotated template held to `crates/llama3` stage by stage, on synthetic models and on the real ones | `crates/tensor/model-prove/tests/llama3.rs`, `tensor model-prove` |

## 13. Open points

- Not reviewed by a second person. No third implementation exists.
- The scheme was tried on two models, Llama 3.2 1B (M30) and Llama 3.1 8B (M31), and no other. Over the 20
  prompts' passes and replies, Llama 3.1 8B's activation's input was clamped 84 times and its residual stream 3
  times; Llama 3.2 1B's activation's input 16 times, its residual stream never (section 10's measure). The units of
  the residual stream, of queries, keys and values come from the calibration text; a text whose values exceed twice
  what calibration saw is clamped, silently.
- The residual stream has 25 bits (`RES_MAX`, as `SPEC-0003`), one unit for the whole model: a model whose
  largest residual values are far above its typical ones keeps fewer bits of the small ones. Whether a
  wider stream, as `SPEC-0004`'s, or a unit per block would follow the float model more closely was not
  measured. A wider stream needs `d * RES_MAX^2` below 2^63, so at most 2^25 - 1 for a width of 4,096.
- The rotation tables are those of the formula, not the float32 tables of the float model, and `n_ctx`
  is 1,024 of the float models' 131,072 positions.
- The converter is not guaranteed to write the same file on every machine (section 8).
