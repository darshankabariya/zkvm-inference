# SPEC-0002. Checked matmul in the guest (design 2)

Status: **Draft**, 20 Nov 2026. Not reviewed. The soundness section is a sketch, not a proof, and no security
level may be claimed from it. The technique is Freivalds' check (1977), long used inside circuits for machine
learning; nothing here is new (`docs/03-prior-art.md`).

## 1. Idea

The guest does not compute a matmul. The host computes it, hands the result to the guest as a hint, and the
guest checks the hint with a random projection. The check costs one pass over the weight matrix per proof
instead of one per token.

## 2. Setting

- `W`: weights, `m x n` integers (int8 in the first target), fixed by the model commitment.
- `X`: inputs, `T x n` integers, one row per token. Already known to the guest: it computed them, or checked
  them, in the previous step.
- `Y`: claimed outputs, `T x m` integers, supplied by the host. Claim: `Y = X W^T`, that is
  `Y[t][i] = sum_j X[t][j] * W[i][j]` over the integers.
- Bounds: with int8 operands, `|Y[t][i]| <= n * 127 * 127`, below 2^31 for every layer width used here. The
  guest reads `Y` as 32-bit words, which bounds the hinted values.
- The integer GPT-2 built since this draft (`SPEC-0003`, 22 Nov 2026) does not use int8 inputs: its
  activations have up to 14 bits against int8 weights. Its section 7 lists the seven kinds of product that
  would be hinted, with the bounds of their operands, and every result is within int32. That list, not the
  int8 example above, is what this check has to cover for the first build. This draft has not been
  reworked for it.

## 3. The check

Work in a prime field `F` of size `p`, chosen so that every integer above maps to a distinct field element.

1. Derive `r` in `F^m` from a hash (section 5).
2. Compute `v = W^T r` in `F^n`: `v[j] = sum_i W[i][j] * r[i]`. Cost: `m * n` field multiply-accumulates,
   once for all tokens.
3. For each token `t`, compute `a_t = sum_i Y[t][i] * r[i]` (`m` multiply-accumulates) and
   `b_t = sum_j X[t][j] * v[j]` (`n` multiply-accumulates).
4. Accept if `a_t = b_t` for every `t`.

Total: `m*n + T*(m + n)` field multiply-accumulates, against `T*m*n` integer ones for computing `Y`.
For one Llama 3.1 8B layer at T = 1,024 that is 2.2 x 10^8 + 8.4 x 10^7 against 2.2 x 10^11.

## 4. Attention products

Both operands are activations, and the causal mask means row `i` uses only columns `j <= i`. Running sums
handle the mask.

- **Scores** `S[i][j] = Q[i] . K[j]` for `j <= i`. Take `r` in `F^T`. Keep the running vector
  `u_i = sum_{j<=i} r[j] * K[j]`. Check `sum_{j<=i} S[i][j] * r[j] = Q[i] . u_i` for each `i`.
- **Value mix** `O[i] = sum_{j<=i} P[i][j] * V[j]`. Take `r` in `F^d`. Compute `z[j] = V[j] . r`. Check
  `O[i] . r = sum_{j<=i} P[i][j] * z[j]` for each `i`.

Each costs about `T^2/2 + 2*T*d` field multiply-accumulates per head, against `T^2/2 * d` integer ones.

## 5. Where the randomness comes from

The guest has no access to a verifier's coins, so the challenge is derived inside the guest from a hash of
everything the prover could otherwise adapt:

- the model commitment and the semantics identifier,
- the prompt and reply,
- **every hinted value**, hashed before any challenge is derived.

A simple discipline: phase one reads all hints of the proof and hashes them; phase two derives every challenge
from that one digest with a distinct label per check, then runs the checks and the ordinary code. All later
inputs `X` are functions of the hints and the public inputs, so they are fixed by the digest.

The hash should be one the zkVM accelerates. Its cost is linear in the number of hinted values.

## 6. Soundness sketch

Suppose `Y != X W^T`. Then some row `d` of `Y - X W^T` is non-zero over the integers, and, by the bounds,
non-zero in `F`. For `r` uniform in `F^m`, `d . r = 0` with probability `1/p`. With `r[i] = rho^i` for one
random `rho`, the probability is at most `(m - 1)/p`.

In the non-interactive setting the prover can try many hints. If the hash behaves like a random oracle and
the prover makes `Q` hash evaluations, a false claim passes with probability at most about `Q * (m - 1) / p`
per check. A field of about 120 bits, or two independent challenges in a 61-bit field, is the working
assumption for the cost estimates. The exact parameters for a stated security level, the composition with the
zkVM's own soundness, and the treatment of many checks sharing one digest still have to be written out and
reviewed (`docs/05-open-questions.md`, Q8 and Q9).

## 7. Sharing across tokens and requests

One challenge serves all `T` tokens of a matrix (section 3). The same holds across the requests of a batch,
provided every request's hints enter the digest before the challenge is derived. The weight pass `m*n` is
then paid once per proof, not once per request.

## 8. Cost model

`model/designs.py` prices a field multiply-accumulate at 15 RISC-V instructions. That figure is an assumption
(Q2). It depends on the word size of the zkVM: a 64-bit instruction set handles a 61-bit field in a few
instructions per limb product, a 32-bit one needs several times more. A first spike on a 64-bit guest
measured 11 cycles for one int8 x field product in the field 2^61 - 1 and 19 for the pair that two challenges
need (`docs/05-open-questions.md`, "What milestone M0 measured"). The spike measured cost only and says
nothing about soundness.

## 9. What stays ordinary code

Everything that is not a product: quantisation, normalisation, table lookups for activations and `exp`,
rotary embeddings, residual additions, arg-max. In design 2 these run as plain RISC-V code and are the largest
remaining cost (`docs/02-designs.md`).

## 10. Open points

- Field and limb layout per instruction set; one 127-bit field or two 61-bit challenges.
- Independent challenges or powers of one challenge.
- How each zkVM passes hints, and what reading a hint costs. For SP1 6.10.0 this was looked at in a spike:
  hints arrive on the input stream, reading costs no cycles, and hashing them with SHA-256 costs 3.41 cycles
  but 12.7 units of prover gas per byte (derived from a measured run; `docs/05-open-questions.md`, Q3). The
  other zkVMs are open.
- The digest discipline when a model is split across several proofs.
- Whether weights are hashed in the guest or bound through the program image.
- A reviewed soundness statement.
