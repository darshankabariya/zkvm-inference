# Architecture of the first prover (design 2, GPT-2 124M)

Written 21 Nov 2026. This is a plan. Nothing in it is built or measured yet. Figures marked "estimate" come
from `model/designs.py` and rest on the assumptions listed in `docs/02-designs.md`.

## Goal

A verifier with no weights and no GPU accepts a proof that a given reply is the greedy output of a committed
integer GPT-2 124M for a given prompt, and rejects the proof when one weight, one prompt token or one reply
token is changed. The prover is an unmodified zkVM. The statement is `specs/SPEC-0001-claim.md`.

## Choices

| Choice | Decision | Why | Reopen if |
|---|---|---|---|
| Design | 2: the guest checks each matmul by random projection | no prover change; matches the thesis | never for this build |
| Model | GPT-2 124M | small; released under OpenAI's Modified MIT License; no system on the benchmark's GPT-2 rung | the integer version cannot reach usable fidelity |
| zkVM | SP1 6.x, proposed (reasons in `docs/04-zkvm-choice.md`) | 64-bit (cheap 61-bit field arithmetic), address space holds the model, published cost model, cycle counts without a GPU | its GPU prover licence forbids this use, or milestone M0 fails |
| Field for the check | 2^61 - 1, two independent challenge vectors, every entry drawn independently | fits 64-bit registers; a false claim passes one check with probability about 2^-122 | the security review asks for something else |
| Integer scheme | to be fixed in milestone M1 | reuse a published scheme if one fits; otherwise the minimal scheme below | |

Two of these are not settled. The zkVM is unconfirmed: the licence of SP1's GPU prover has not been read,
and SP1 has not been run on the development machine. The field parameters are a working assumption: the
2^-122 is the chance for one fixed false claim, and what security level that gives against a prover who can
retry, across all checks and together with SP1's own level, has not been worked out (`specs/SPEC-0002`,
section 6). Challenge entries must be independent; powers of one random number would be far weaker here,
because the output head is 50,257 wide.

## Components

```
convert/        Python. Published GPT-2 weights -> integer weights file + commitment + fidelity report.
crates/model/   Rust, no_std. The integer forward pass and the tables. Shared by host and guest.
crates/check/   Rust, no_std. Field arithmetic, challenge derivation, the matmul and attention checks.
crates/guest/   The SP1 program. Two modes behind one flag: "plain" (design 1) and "checked" (design 2).
crates/host/    CLI: witness (native run that produces the hints), execute (cycle counts), prove, verify.
crates/verifier/ Verifies a proof against public inputs only. No weights.
tests/          Bit-exact tests (Python vs Rust vs guest), and the three tamper tests.
```

`crates/model` is compiled twice: natively in the host to produce the hints, and for RISC-V in the guest.
One source, so the two cannot drift.

## Data flow

```
published weights --convert--> weights.bin + commitment C + fidelity report
prompt, reply ---------------+
                             v
host: native integer forward pass  ->  hints: every matmul output and attention product
                             v
guest (inside the zkVM):
  1. read public inputs: C, prompt, reply, semantics id
  2. read weights; hash them; require the hash to equal C
  3. read all hints; hash them into one digest
  4. derive every challenge from (C, prompt, reply, digest, label)
  5. per layer: check each hinted product; compute everything else as ordinary integer code
  6. at each reply position: arg-max of the logits must equal the reply token
  7. commit the public inputs as the proof's public values
                             v
proof  -->  verifier: checks the zkVM proof, the program identity and the public values
```

Step 3 before step 4 is necessary for the check to be sound: no challenge exists until every claim is
fixed. It is not the whole argument, which is still a draft (`specs/SPEC-0002`).

The proof handed to the verifier is SP1's compressed proof, one constant-size proof for the whole run. The
program identity it is checked against must be reproducible, so the guest build has to be pinned.

## Minimal integer scheme (default if nothing published fits)

This scheme is a sketch. It has not been run, and its fidelity is unknown until M1.

- Weights: int8, one scale per output row. Activations entering a matmul: int8, one scale per token.
- Accumulators: exact int32. Residual stream: int32 fixed point.
- GELU and exp: lookup tables over a clamped integer input.
- LayerNorm: integer mean and variance, integer inverse square root, fixed-point scale.
- Softmax: exp table, integer sum, integer division.
- Every operation is defined once in `specs/SPEC-0003-integer-gpt2.md` and implemented three times (NumPy,
  native Rust, guest) with bit-exact tests between them.

Fidelity is reported, not gated: top-token agreement with the float model on a fixed prompt set.

## What the proof does and does not claim

As `SPEC-0001`: the committed integer model's greedy reply. Not claimed: closeness to the float model, hiding
of weights or prompt, any security level beyond what SP1 states plus the unreviewed check of `SPEC-0002`.
The first release is a research prototype and says so.

## Size and cost (estimates)

| Quantity | Design 1, plain | Design 2, checked |
|---|---|---|
| Cycles, full request (512 + 512) | 5.7 x 10^11 | 1.3 x 10^10 to 2.6 x 10^10 |
| GPU time on SP1's published rate | 20 hours | 27 to 55 minutes |
| Rental cost per reply at $0.60 per RTX 5090-hour | $12 | $0.27 to $0.56 |

Consequences for the build:

- Cycle counts come from SP1's executor on a laptop and cost nothing. Design 1 is only ever run on a short
  request (16 + 16 tokens) to measure the ratio.
- Weights are 124 MB. Hashing them in the guest is expected to add about 10^9 cycles (estimate, not derived).
- The hints for a full request are 1.96 x 10^8 values, 0.78 GB as 32-bit integers (derived). The estimates
  above price reading and hashing them at 10^9 cycles; a second guess of 15 cycle-equivalents per value
  gives 2.9 x 10^9, which would add about 15 % to the design 2 figures. M3 measures it.
- Proving needs an NVIDIA GPU with at least 24 GB (SP1's documentation). The whole build is planned inside a
  rental budget of US$30 (`BUILD-PLAN.md`).

## Risks, in order

1. **The integer model.** It is the largest piece of work and decides fidelity. Mitigation: milestone M1
   ends with a go or no-go on fidelity before any zkVM work.
2. **Cycles above the estimate.** The 15 instructions per field multiply and 5 to 40 per other value are
   guesses. Mitigation: M2 and M3 measure them before any GPU is rented.
3. **Soundness of the check.** Mitigation: `SPEC-0002` is completed and read by a second person before any
   public claim; until then the word "sound" is not used.
4. **Toolchain friction** (memory limits, hint size, proving memory). Mitigation: M0 is a spike that proves a
   trivial guest end to end first.
5. **Licence of the GPU prover.** Mitigation: read it in M0; fall back to ZisK, then OpenVM
   (`docs/04-zkvm-choice.md`).
