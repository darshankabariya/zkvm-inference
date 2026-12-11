# 00. The question and the yardstick

## The question

Where does the overhead go when a general-purpose zkVM proves a transformer forward pass, quantitatively, and
what is the smallest set of changes that brings a VM-based prover to about 1,000 to 10,000 times plain serving
cost on one data-centre GPU, for any model built from a standard operation set?

## Why a VM at all

Three kinds of prover exist for model inference:

| Kind | Proves | New model needs |
|---|---|---|
| One-model prover | one architecture, hand-built | a new prover or a large rewrite |
| Operation library | any model built from supported operations | new code for each unsupported operation |
| General-purpose zkVM | any program | nothing in the prover; the model is a program |

The thesis under test is generality: when a new model or architecture appears, the prover should not change,
or should change once and minimally. Cost is the obstacle. This project asks how much of the cost is
unavoidable.

Milestone M10 (26 Nov 2026) put the thesis to one test. A second architecture, Gemma 3 270M (Google's model,
released under the Gemma Terms of Use, https://ai.google.dev/gemma/terms), was proved as a second
guest program by the same SP1, the same verifier code and the same checks as GPT-2 124M. No line of the zkVM, the
claim, the verifier or the checks changed; the code of the checks gained two functions, because it had taken the
sizes of the matrix products from the first model's configuration. Its full request costs 1.20 x 10^5 times its
serving cost on one L40S, beside GPT-2's 8.02 x 10^4 (derived; one proof and one serving run each, on other machines:
`../research/runs/M10-exit-test.md`). Milestone M12 (28 Nov 2026) proved and served both on one machine, with a
pass of the check reworked and a patched build of SP1's GPU server (not SP1's code; the zkVM, its proof system and its verifier are SP1's
own): 1.27 x 10^5 beside 9.93 x 10^4 (derived; one
proof each; that machine proved the earlier programs 1.191 and 1.328 times as slowly as theirs had:
`../research/runs/M12-exit-test.md`); and again on a faster machine with SP1 as released: 1.11 x 10^5 beside
9.32 x 10^4 (derived; `../research/runs/M12-full-requests.md`). Two models are two models, not "any model".

## The yardstick

The "cost vs serving" multiple of the inference-proofs benchmark, as defined at
https://inferenceproofs.ai/checks under Figures (read 20 Nov 2026; release v1.0, runs to 2026-11-16):

- One request is 512 prompt tokens and 512 reply tokens, greedy decoding, every reply token checked.
- **m** is GPU-seconds per proved reply, generation included. **b** is GPU-seconds per reply when the same
  request is served without a proof at full load on the fewest H200 GPUs that hold the model.
- Cost vs serving is m over b. Equivalently, served tokens per second over proved tokens per second.

For Llama 3.1 8B the benchmark measures 11,876 served tokens per second per H200, so b = 512 / 11,876 =
0.0431 GPU-seconds per reply (derived). A multiple of 10^5 therefore means about 4,300 GPU-seconds, a little
over an hour, to prove one reply.
Llama 3.1 8B is Meta's model, released under Meta's Llama 3.1 Community License Agreement; `scripts/m30-setup.sh`
downloads it from Meta's repository, and whoever runs that script is bound by it.

Two hand-built systems are on the benchmark in its release v1.0, with runs to 16 Nov 2026 (measured by the
benchmark): 62,160 on Llama 3.1 8B and 1,317 on Llama 4 Maverick. No zkVM is listed.

Limits of using this yardstick here: no zkVM has a published rate on an H200, so every multiple in this
repository names the GPU its rate came from and applies no conversion.

## Hypotheses about where the cost goes

Written before the baseline was computed; `01-baseline.md` gives a verdict on each.

- **(a) Instruction overhead.** A matmul inner loop takes several RISC-V instructions per multiply-accumulate.
- **(b) Memory checking.** Every load and store, and every register access, is checked for consistency.
- **(c) Commitment cost per trace cell.** The whole execution trace is committed and proved, cell by cell.
- **(d) Width mismatch.** An 8-bit product is proved inside 31-bit or 64-bit machinery.
- **(e) Recursion and aggregation.** Many segment proofs are folded into one.
- **(f) No reuse across tokens.** Every token pays for every weight again.

## Terms

- **MAC**: one multiply-accumulate, `acc += w * x`.
- **Cycle** (or step): one executed RISC-V instruction inside the zkVM.
- **Guest**: the program the zkVM proves. **Host**: the untrusted machine that runs the prover.
- **Hint**: a value the host hands to the guest. The guest must check it; it is not trusted.
- **Precompile** (also extension, accelerator, delegation): a dedicated circuit inside a zkVM for one
  expensive operation, called from the guest.
- **Trace cell**: one field element of the execution trace the prover commits to.
- **Kernel**: here, one way of writing the matmul inner loop (plain, unrolled, packed).
- **Random-projection check** (Freivalds' check): to check a claimed product `Y = X W^T`, pick a random
  vector `r` and check `Y r = X (W^T r)`. It costs one pass over `W` instead of one multiply-accumulate per
  entry of `Y` per entry of a row of `W`.
