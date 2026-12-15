# zkvm-inference v0.2.0

**15 Dec 2026.** Version 2: a new design that proves a language model's full request on one GPU, one prover for
several models, and a stated integrity bound with its assumptions written out.

## What is new since version 1

- **A new design.** Version 1 ran the whole model as plain code inside the zkVM. Version 2 proves the model's tensor
  work with this repository's own prover on the GPU; a program in SP1 6.10.0, as released, verifies that proof; and
  SP1 proves the program's run. The result is still one SP1 compressed proof, checked on a laptop with no GPU
  ([the design](https://github.com/darshankabariya/zkvm-inference/blob/v0.2.0/docs/07-stage4-build-b.md), [both designs side by side](https://github.com/darshankabariya/zkvm-inference/blob/v0.2.0/docs/02-designs.md)).
- **A much lower cost.** Proving GPT-2 124M's full request of 512 + 512 tokens went from 80,200 times the cost of
  serving it to 5,364 times (below).
- **One prover for several models.** A model is a description file (`descriptions/`), read by one recorded program:
  GPT-2 124M, Gemma 3 270M and Llama 3.2 1B are proved by the same program. A model whose operations the library has
  needs a description and its integer weights, and nothing else of the program ([`ADDING-A-MODEL.md`](https://github.com/darshankabariya/zkvm-inference/blob/v0.2.0/ADDING-A-MODEL.md)).
- **Sessions.** `tensor card-session` proves many requests in one process: the weights, their commitment and SP1's
  key are set up once, and each proof is written as soon as it is made. Replies are written in parallel, and a build
  for CPUs with AVX-512 makes the same proof faster ([`INTEGRATION.md`](https://github.com/darshankabariya/zkvm-inference/blob/v0.2.0/INTEGRATION.md)).
- **Stronger draws and a stated bound.** Every challenge is drawn from three words of the transcript, and a proof of
  work of 16 bits stands before the lookups' challenges and each opening's queries. For the first time the project
  states a conjectured soundness bound, with its basis, unit and adversary (below).
- **Trust assumptions written out**, in [`SECURITY.md`](https://github.com/darshankabariya/zkvm-inference/blob/v0.2.0/SECURITY.md): what a proof rests on, and what its reader
  still has to trust or compare.
- **Ready for the inference-proofs benchmark.** An adapter for its harness proves a session the benchmark's way, and
  was tested on one H200 (below).

## Speed

GPT-2 124M, 512 prompt tokens and a greedy reply of 512 tokens. A multiple of serving cost is GPU time to prove a
reply over GPU time to serve it.

| | Version 1 | Version 2 |
|---|---|---|
| Card | NVIDIA L40S | NVIDIA H200 |
| Proving time | 41.4 min, one request | **74.1 s a reply**, in a session of five |
| Over serving | 80,200x, serving measured on an L40S | **5,364x**, the benchmark's serving time for an H200; **5,581x**, serving on the same machine |
| Proof | 1.28 MB | 1.28 MB |
| Verify on a laptop | 0.55 s | 0.03 s |

The two versions ran on different cards, so the table sets the multiples side by side, not the times. Version 2's
time a reply is the benchmark's: the prove call, 387.977 s, less the writing of the five replies, 17.705 s, over five.
It holds the set-up once a session, 14.874 s. Each request then took the witness 13.581 s, the tensor proof 28.340 s
and SP1's proof 27.789 s, the means of five (measured; [record](https://github.com/darshankabariya/zkvm-inference/blob/v0.2.0/research/runs/M35-h200.md), derived by
`model/m35_h200.py`). The benchmark's serving time, 0.013806 GPU-seconds a reply in 32-bit floats, is asserted: this
project did not reproduce it. Serving on the same machine was measured the benchmark's way, with vLLM 0.32.0 untuned,
at 0.013269 GPU-seconds; its top rung, 2,048 requests at once, did not run (vLLM takes at most 1,024 prompts a
request). One session, so no spread is known. Version 1's figures are of [its record](https://github.com/darshankabariya/zkvm-inference/blob/v0.2.0/research/runs/M9-exit-test.md)
(`RESULTS.md`).

One request proved alone, the proof that this release carries, took 66.556 s, without the set-up
([record](https://github.com/darshankabariya/zkvm-inference/blob/v0.2.0/research/runs/M34-h200.md)). Gemma 3 270M's and Llama 3.2 1B's full requests took 121.1 s and 204.3 s
alone on another H200, 6,195x and 12,665x serving on that machine in bfloat16 ([record](https://github.com/darshankabariya/zkvm-inference/blob/v0.2.0/research/runs/M32-h200.md),
with the program before the stronger draws).

## Integrity and trust

A proof states that the integer model whose weights file has the root `R`, given this prompt, gives this greedy reply,
computed as the model's description says. `VERIFIED` means that SP1's verifier accepts the proof for the recorded
program and that the public values are the claim, `C` and the SHA-256 of the model's description.

**The conjectured bound.** For this program and one proof of one request of 512 + 512 tokens, a classical prover that
makes at most Q calls to the hash functions is accepted while the statement's relations or lookups do not hold for
the claim, `R` and `C` with probability at most Q x 2^-100.25 + Q^2 x 2^-247.9 + e_SP1, where e_SP1 is SP1's part as
SP1 6.10.0's code states it ([`SECURITY.md`](https://github.com/darshankabariya/zkvm-inference/blob/v0.2.0/SECURITY.md#what-a-proof-of-build-b-rests-on);
[the derivation](https://github.com/darshankabariya/zkvm-inference/blob/v0.2.0/research/soundness-bound-build-b.md)). Build B's stated soundness level is this conjectured bound:
its basis is heuristic, and no written argument yet covers its protocol as composed.

What the bound rests on: SHA-256 taken as a random oracle and SP1's Poseidon2 permutation as a random permutation;
the proximity of Reed-Solomon codes; no trusted setup. What a reader still trusts or checks:

- the verifiers' code: this repository's is not audited, and SP1's audits were not examined here;
- that the weights file behind `R` is a valid one;
- the reader's own comparisons: `R`, the prompt and the reply, and the model's description by its SHA-256, which
  nothing in the proof ties to `R`.

A proof does not hide the weights, proves greedy replies only, and proves the integer model, not the float model a
provider serves: GPT-2 124M's integer model picks the float model's top token at 98.13 % of the positions of this
repository's 20 prompts.

## How it was tested

- **Changed proofs refused.** For each of the three models, a word changed at each place of a proof was refused, and
  53, 58 and 56 tamper cases were refused by the program, each for its own reason, on requests of 16 + 16 tokens. The
  check below refuses nine changed copies of the release's proof. A refused case shows that this change was refused,
  and nothing about changes that were not tried.
- **On one H200 through the benchmark's harness**, with the adapter on a fork of the benchmark's repository
  ([`systems/zkvm-inference`](https://github.com/darshankabariya/inference-proofs/tree/d5d8de30ef53b44a97ff9377cf6b6216305ab46f/systems/zkvm-inference)):
  the image built on the machine with the benchmark's build command; a session of five requests proved; the five
  proofs verified inside the image with no GPU and no network, and again on a laptop; the benchmark's controls
  refused (a changed reply token, a changed prompt token, a proof against a changed weight's root, and three proofs
  made with a changed weight); the replies the same, byte for byte, as an earlier run's on another H200; the two CPU
  builds gave the same tensor proof; the adapter's timed phases summed to the prove call within 0.1 %
  ([record](https://github.com/darshankabariya/zkvm-inference/blob/v0.2.0/research/runs/M35-h200.md)).
- **The adapter's image** also builds with the benchmark's own image workflow, on the fork's CI.
- **The suite**: `scripts/test-all.sh` ([`BUILDING.md`](https://github.com/darshankabariya/zkvm-inference/blob/v0.2.0/BUILDING.md)).

## The machine

One rented NVIDIA H200 (143,771 MiB, driver 580.196.07, CUDA 13.0) with 16 CPUs of an Intel Xeon Platinum 8468 and
196 GiB of memory; SP1 6.10.0's CUDA prover. The session used 61,849 MiB of the card at its peak. The run took 0.73
GPU-hours, the machine's whole rental (derived, [record](https://github.com/darshankabariya/zkvm-inference/blob/v0.2.0/research/runs/M35-h200.md)).

## The proof

| File | Bytes | SHA-256 |
|---|---|---|
| `gpt2-124m-512x512-build-b.proof` | 1,276,795 | `492416aac42ec150309a2ee47306c2c95707afb6c44735305910e4758b3ca4c0` |

SP1's compressed proof of GPT-2 124M's full request, `tests/requests/gpt2-512x512.txt`, made on one H200 on 13 Dec
2026 ([record](https://github.com/darshankabariya/zkvm-inference/blob/v0.2.0/research/runs/M34-h200.md)). Its program is tracked: `programs/tensor-model-guest`, 1,609,104 bytes,
SHA-256 `cfcd7e44bc340490cee9daffe626df9312637825541123dbccf5200355706052`, verifying key hash
`0x0010a84d68c8c0610a48cdcc2e4c2a20bf4a1e4bfde1d0303bca4450fbeef3d3`
(`crates/tensor-model-verifier/program.txt`). The public values, 4,226 bytes: the claim (`R`
`96361072cd714a5d92d06515d21a634db86b13127fc73b3372464f015e687777`, the prompt's and the reply's token ids), `C`, and
the SHA-256 of GPT-2 124M's description, `0f71adab7929bf10a3f51a5effdf0f4f54e27629003f5946b3007a0203a0e426`
([`SPEC-0001`](https://github.com/darshankabariya/zkvm-inference/blob/v0.2.0/specs/SPEC-0001-claim.md), section 10). The file holds no weight, no tensor proof and no tokenizer.

## Check it

Rust, Python 3 and curl; no GPU, weights or SP1 toolchain:

```sh
git clone https://github.com/darshankabariya/zkvm-inference.git
cd zkvm-inference
git checkout v0.2.0
scripts/verify-release-b.sh
# last line: BUILD B'S PROOF VERIFIED, 9 CHANGED CASES REFUSED
```

The script downloads the proof, holds it to `release/v0.2.0/SHA256SUMS`, builds the verifier and verifies the proof
against the tracked request, `R` and GPT-2 124M's description, then refuses nine changed copies, each for its reason.
A proof verifies only against the program that made it: once `main` moves on, run it at this tag. Version 1's two
proofs verify at the tag `v0.1.0`.

## The models

GPT-2 124M was released by OpenAI under its Modified MIT License
(https://github.com/openai/gpt-2/blob/9b63575ef42771a015060c964af2c3da4cf7c8ab/LICENSE). Gemma 3 270M is Google's
model, released under the Gemma Terms of Use (https://ai.google.dev/gemma/terms); whoever runs `scripts/m10-setup.sh`
is bound by them. Llama 3.2 1B is Meta's model, released under Meta's Llama 3.2 Community License Agreement; whoever
runs `scripts/m30-setup.sh` is bound by it. Naming a model says which model was run; it suggests no endorsement by its
maker.

## Licence

Apache License, Version 2.0 or MIT, at your option (`LICENSE-APACHE`, `LICENSE-MIT`). The models keep their own
terms.
