# zkvm-inference

**Proofs of language-model inference from a general-purpose zkVM: a new model is a new program, not a new
prover.**

> **Status, 27 Nov 2026.** This is a research prototype, and all eleven build milestones (M0 to M10) have passed.
> There is a command that makes a proof and a verifier for it. An integer version of GPT-2 124M was proved
> with SP1's CUDA prover on one rented NVIDIA L40S, on requests of up to the full 512 prompt + 512 reply tokens,
> and then a second architecture, Gemma 3 270M, as a second program for the same prover (its full request costs
> 1.20 x 10^5 times its serving cost, derived).
> Every proof was verified on a laptop with no weights and no GPU. Proving the full request of GPT-2 124M costs
> 8.02 x 10^4 times the GPU time of serving it (derived; one L40S against one L40S, serving not tuned, the float model
> served and the integer model proved). **No security claim is made:** the
> specification of the check is a draft nobody else has reviewed, and the code is unaudited.

## Why this project

When you call a language model through an API you get an answer, but no evidence of which model produced it,
or that it was run on your prompt at all. A proof of inference is that evidence. It is a small file that
anyone can check in a fraction of a second, without the model's weights and without a GPU.

Today's fastest proofs of inference are hand-built for one model family. A new architecture then needs new
prover work. A **zkVM** goes the other way: it proves that an ordinary program ran correctly, whatever the
program is. If the model is "just a program", a new model needs no new prover. The price is cost. This
project measures that price, finds where it comes from, and looks for the smallest change that makes it
bearable.

| Kind of prover | Proves | A new model needs |
|---|---|---|
| One-model prover | one architecture, hand-built | a new prover or a large rewrite |
| Operation library | any model built from the operations it supports | new code for each unsupported operation |
| General-purpose zkVM (this project) | any program | nothing in the prover: the model is a program |

The yardstick is public: the "cost vs serving" multiple of the
[inference-proofs benchmark](https://inferenceproofs.ai/checks). It is the GPU time to prove one reply
(512 prompt and 512 reply tokens, greedy) divided by the GPU time to serve it. The question this project
asks is how close a general-purpose zkVM can get to 1,000 to 10,000 times serving
([`docs/00-question.md`](docs/00-question.md)).

## The idea: check the matrix products, do not compute them

Almost all the work of a transformer is matrix products: 97.26 % of the cycles when GPT-2 124M ran as plain
code inside the zkVM (milestone M2; cycles measured, share derived). Proving every multiply-add one by one is
what makes a zkVM slow at this.

So the zkVM does not compute them:

1. The untrusted host computes every matrix product natively and hands the results to the program as
   **hints**.
2. The program inside the zkVM hashes all the hints, derives random challenges from that hash, and checks each
   product with a **random projection** (Freivalds' check). That costs one pass over the weights instead of
   recomputing the product.
3. Everything else (attention, GELU, LayerNorm, the choice of each reply token) the program computes itself,
   as ordinary code.

```mermaid
flowchart LR
  H["Host, untrusted<br/>computes every matrix product"] -->|"results as hints"| G
  subgraph G ["Guest program in SP1, proved"]
    direction TB
    A["hash all hints, derive the challenges"] --> B["check every product<br/>by a random projection"]
    B --> D["compute everything else<br/>and the reply tokens"]
  end
  G --> P["one proof"]
```

The zkVM itself, SP1, is not changed: the check is a library in the guest program. On a request of 16 + 16
tokens the checked program took 7.40 times fewer cycles than the same program computing the products
(milestone M3; derived from measured runs). The ideas are not new. The check dates from 1977 and is standard in circuits for machine learning. What
this project did not find elsewhere is a built and measured implementation on a general-purpose GPU zkVM for a
real language model ([`docs/03-prior-art.md`](docs/03-prior-art.md)).

## What has been achieved

| | Result | Grade |
|---|---|---|
| The full request, 512 + 512 tokens, proved on one NVIDIA L40S | **2,484.701 s** of proving, on a machine with more CPUs for its container and eight of SP1's core workers; 4,673.533 s at M8 | measured, one proof each (M9, M8) |
| Size of that proof | 1,276,755 bytes | measured |
| Verifying it | 0.16 s on a laptop, with no weights, no hints and no GPU | measured, one run |
| Cost against serving, the yardstick | **8.02 x 10^4**, from 1.51 x 10^5 at M8 and 2.05 x 10^5 at M6. One L40S proving against one L40S serving with vLLM; the serving setup was not tuned; the float model was served and the integer model proved | derived |
| A cheaper program (M7) | 31.00 % less prover gas and 14.80 % fewer cycles on the full request, with the same replies bit for bit | derived from measured runs |
| Fidelity of the integer model | it picks the float model's top token at 1,050 of 1,070 positions, 98.13 %, on 20 prompts written for this repository | counts measured, percentage derived |
| A second architecture (M10) | Gemma 3 270M (Google; 18 blocks, a window of 512 positions in 15 of them, one key-value head for four query heads, a vocabulary of 262,144) proved by the same SP1 and the same verifier code as a second program: the full request in **5,254.337 s**, **1.20 x 10^5** times its serving cost. The check gained two functions that take the sizes of the products from the model; no existing line of it changed, and GPT-2's program is the same file | measured, one proof; multiple derived. Another model, program and machine than the rows above |
| Tampering | each of 27 changed inputs (a weight, a prompt token, a reply token or a hint) was refused with the reason named; the verifier refused 10 changed proofs and claims for each proof | measured. This shows nothing about changes that were not tried |

**From the first idea to today**, the full request on one L40S:

| Stage | Proving | Multiple of serving cost | Grade |
|---|---|---|---|
| Serving one reply with vLLM, not tuned | 0.031 GPU-seconds | 1 | derived from measured runs |
| Design 1: the whole model as ordinary code in the zkVM | 166,619 to 247,300 s, 46 to 69 hours | 5.38 x 10^6 to 7.99 x 10^6 | projected: never run on this request or proved |
| Design 2: check the matrix products instead of computing them (M6) | 6,358.076 s | 2.05 x 10^5 | measured; multiple derived |
| Design 2 with a cheaper hash for the hints and tuned code (M8) | 4,673.533 s | 1.51 x 10^5 | measured; multiple derived |
| The same program on a better machine, with SP1's settings for more shards at once (M9) | **2,484.701 s** | **8.02 x 10^4** | measured; multiple derived |

Design 1's row assumes it would prove at design 2's rate (`python3 -I model/serving.py --design1` prints the
assumptions); on that basis the proof of M8 is 35.7 to 52.9 times cheaper than design 1 (projected; the projection was not
made again for the machine and settings of M9).

All figures are for this project's own programs, not a benchmark of SP1 or of the card. Every table, with its
record, is in [`RESULTS.md`](RESULTS.md).

| Milestone | Date | What it showed | Record |
|---|---|---|---|
| M0 | 21 Nov 2026 | SP1 installs and runs; its licence read (MIT or Apache-2.0); a guest reads 100 MB of input | [M0](research/runs/M0-exit-test.md) |
| M1 | 22 Nov 2026 | an integer GPT-2 124M; NumPy and Rust give the same integers bit for bit | [M1](research/runs/M1-exit-test.md) |
| M2 | 22 Nov 2026 | the whole model as plain code in the zkVM (design 1): 24,147,804,228 cycles for 16 + 16 tokens | [M2](research/runs/M2-exit-test.md) |
| M3 | 22 Nov 2026 | check, do not compute (design 2): 3,260,186,740 cycles for 16 + 16 tokens; the full request runs | [M3](research/runs/M3-exit-test.md) |
| M4 | 22 Nov 2026 | tamper tests: each change tried is refused, for its reason | [M4](research/runs/M4-exit-test.md) |
| M5 | 22 and 23 Nov 2026 | a prover command and a verifier; the first proofs of GPT-2, of 16 + 16 and 64 + 64 tokens | [M5](research/runs/M5-exit-test.md) |
| M6 | 23 Nov 2026 | the full request proved, in 6,358.076 s | [M6](research/runs/M6-exit-test.md) |
| Serving | 23 Nov 2026 | the time to serve GPT-2 124M on the same model of card, so the multiple can be stated | [serving](research/runs/serving-time.md) |
| M7 | 24 Nov 2026 | a cheaper program: the digests by SP1's Poseidon2, the code outside the products tuned | [M7](research/runs/M7-exit-test.md) |
| M8 | 24 Nov 2026 | the cheaper program proved: the full request in 4,673.533 s | [M8](research/runs/M8-exit-test.md) |
| After M8 | 24 Nov 2026 | the cheaper program on 64 + 64 tokens: 1,204.220 s, 0.835 times the proof of the program of M3 | [64 + 64](research/runs/M8-64x64.md) |
| M9 | 25 Nov 2026 | feeding the GPU: SP1's GPU server read in its source; the full request in 2,484.701 s on a better machine with SP1's settings, 0.532 times M8 (one proof each) | [M9](research/runs/M9-exit-test.md) |
| M10 | 26 Nov 2026 | a second architecture, Gemma 3 270M, as a second program for the same prover: its full request proved in 5,254.337 s, 1.20 x 10^5 times its serving cost; the check gained two functions; nothing in SP1, the claim or the verifier's code changed | [M10](research/runs/M10-exit-test.md) |

## How it would work in a data centre

This is how the pieces would fit together in a real service. The prover, the verifier and the scripts for a
GPU machine are built. The queue, the delivery of proofs and serving the integer model at speed are not.

```mermaid
flowchart LR
  subgraph once ["Once per model"]
    W["Integer weights file"] --> C["Model commitment<br/>SHA-256, published"]
  end
  U["User"] -->|"prompt"| S["Serving GPUs<br/>integer model, greedy"]
  S -->|"reply"| U
  S -->|"prompt + reply"| Q["Proof queue"]
  Q --> X["Witness: native forward pass<br/>writes the products as hints"]
  X --> P["GPU prover: SP1 proves<br/>the guest that checks the hints"]
  P -->|"proof, about 1.3 MB"| V["Verifier: user, auditor<br/>or benchmark"]
  C --> V
  V --> R["accept, or refuse with the reason<br/>no weights, no GPU"]
```

1. **Publish the model commitment once.** It is the SHA-256 of the integer weights file, so anyone holding the
   file can check it with `sha256sum`. The weights themselves need not be published.
2. **Serve as usual.** The reply must be the one the integer model gives under greedy decoding, because that
   is what the proof is about ([`specs/SPEC-0001-claim.md`](specs/SPEC-0001-claim.md)). Serving the integer
   model on GPUs at full speed is not built; the serving time above was measured on the float model.
3. **Prove off the serving path.** The prompt and the reply go to a queue. A prover machine runs the integer
   model natively to write the hints (782,698,496 bytes for the full request, derived from the model's
   dimensions), then SP1's GPU prover proves the guest program that checks them. Weights and hints never
   leave the provider.
4. **Hand over the proof** with the reply, or when it is asked for.
5. **Verify anywhere.** `intgpt2-verify` takes the proof, the prompt and reply tokens and the published
   commitment. It either accepts or names the reason it refuses: another program, another model, another
   prompt or reply, a changed proof.

**What a provider could do with it today.** Proving a full request of GPT-2 124M costs about 8.02 x 10^4 times
the GPU time of serving it, and of Gemma 3 270M about 1.20 x 10^5 times (derived, above). That is research cost, not production cost. The realistic uses are proving a
sample of replies chosen after they were served, or proving a reply only when someone disputes it. Neither
pattern is built or measured here, and neither is a security claim.

**What a real service would still need:**

- sampling with a temperature (only greedy replies are proved);
- batches of requests that share the binding of the weights (today it is one proof per request);
- larger models (only GPT-2 124M and Gemma 3 270M were run; Llama 3.1 8B is projected);
- zero knowledge, that is hiding the weights, which the first version does not attempt (an open decision,
  [`plan/DECISIONS.md`](plan/DECISIONS.md), P-6);
- a reviewed soundness argument for the check.

## What is next

We will keep cutting the cost of design 2, then move the heaviest work into precompiles in the zkVM (one for
inner products, then a small set for tensors: designs 3 and 4 in [`docs/02-designs.md`](docs/02-designs.md)). The
research goes on until a general-purpose prover reaches the target of the question: about 1,000 to 10,000 times
the cost of serving. The order of the work is in [`plan/ROADMAP.md`](plan/ROADMAP.md).

## Read more

| To find | Read |
|---|---|
| The research in ten lines, and the order to read the rest | [`docs/README.md`](docs/README.md) |
| Questions already asked, with answers | [`docs/FAQ.md`](docs/FAQ.md) |
| Why ordinary code cannot reach the target | [`docs/01-baseline.md`](docs/01-baseline.md) |
| The designs, how each works and what it costs | [`docs/02-designs.md`](docs/02-designs.md) |
| Prior art | [`docs/03-prior-art.md`](docs/03-prior-art.md) |
| Why SP1 was chosen | [`docs/04-zkvm-choice.md`](docs/04-zkvm-choice.md) |
| What a proof states; the check; the integer GPT-2; the integer Gemma 3 | [`specs/SPEC-0001-claim.md`](specs/SPEC-0001-claim.md), [`specs/SPEC-0002-checked-matmul.md`](specs/SPEC-0002-checked-matmul.md), [`specs/SPEC-0003-integer-gpt2.md`](specs/SPEC-0003-integer-gpt2.md), [`specs/SPEC-0004-integer-gemma3.md`](specs/SPEC-0004-integer-gemma3.md) (all drafts) |
| Every measured table | [`RESULTS.md`](RESULTS.md) |
| Layout, set-up, tests and how to reproduce each number | [`BUILDING.md`](BUILDING.md) |
| The code | [`crates/README.md`](crates/README.md) |
| What was done and found, day by day | [`research/log.md`](research/log.md) |

## How numbers are graded

- **measured**: a run with a public method, by a named party, or a count read from source code or compiler
  output at a named commit.
- **derived**: computed here from cited inputs; the arithmetic is in `model/`.
- **projected**: an estimate of something that does not exist yet.
- **asserted**: a project reporting on its own system, including self-reported leaderboard entries.

A derived number is never presented as measured. Vendor figures stay "asserted" until reproduced.

## Credit

This work rests on public material from many projects: the inference-proofs benchmark, the zkVM teams (SP1,
OpenVM, RISC Zero, ZisK, ZKsync Airbender, Jolt), the Ethereum Foundation's zkEVM benchmark runs, ethproofs,
the stele and tessera design documents, OpenAI's GPT-2 as hosted by Hugging Face, and the published work
on integer-only inference that the integer scheme draws on. Full list with links and dates: [`docs/06-sources.md`](docs/06-sources.md).

## Licence

Not chosen yet. It will be set before the repository is made public (`plan/PUBLIC-RELEASE-CHECKLIST.md`).
