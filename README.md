# zkvm-inference

A laptop can verify a proof that a language model gave this reply to this prompt. This repository makes such
proofs inside a general-purpose zkVM, for an integer version of the model, and the same prover has done it for
two different models.

**Research code: two models proved end to end; no security claim yet.**

<p align="center">
  <img src="docs/figures/one-prover.svg" width="100%"
       alt="One prover, swappable ends. Fixed, the same for both models: the request, SP1's RISC-V zkVM, unmodified, the check of every matrix product inside it, one proof, and the verifier on a laptop with no GPU. Swapped: the model (GPT-2 124M, Gemma 3 270M, or your model), which brings its own guest program, and the proving hardware (a CPU for small models, an NVIDIA GPU for both full requests).">
</p>

Each model is its own guest program, with its own key and its own build of the verifier. What is drawn solid
was the same for both, with one exception: the check had taken the sizes of the matrix products from GPT-2's
configuration, so it gained two generic functions for Gemma 3 (no existing line changed). GPU proving is
NVIDIA-only (SP1's CUDA prover) and was measured on one card, an L40S; the full requests were not proved on a
CPU.

| Model | Request | Proving time | Proved on | Proof size | Verified on | Cost against serving | Grade | Record |
|---|---|---|---|---|---|---|---|---|
| GPT-2 124M (OpenAI) | 512 prompt + 512 reply tokens | **2,484.701 s** | one rented NVIDIA L40S | 1,276,755 bytes | a laptop, no GPU, in 0.55 s | **8.02 x 10^4** times | time and size measured, one proof; multiple derived | [GPT-2](research/runs/M9-exit-test.md) |
| Gemma 3 270M (Google) | 512 prompt + 512 reply tokens | **5,254.337 s** | one rented NVIDIA L40S, another machine | 1,276,757 bytes | a laptop, no GPU, in 0.38 s | **1.20 x 10^5** times | time and size measured, one proof; multiple derived | [Gemma 3](research/runs/M10-exit-test.md) |

"Cost against serving" is the GPU time to prove one reply over the GPU time to serve it: one L40S proving against
one L40S serving with vLLM (GPT-2 124M was served on another machine than the one that proved it), serving not
tuned, the float model served and the integer model proved. What is proved is an integer version of each model,
which agrees with the float model's top token at 98.13 % and 95.85 % of the positions of 20 short prompts
(counts measured, percentages derived). The two rows
differ in the model, the program and the machine, so they are not a comparison of one thing changed. These are
measurements of this repository's own programs, not a benchmark of SP1 or of the card. Every table, with its
record: [`RESULTS.md`](RESULTS.md).

## Why this exists

When I call a model through an API, I get an answer and no evidence of which model produced it, or that it ran
on my prompt at all. A proof of inference is that evidence: a small file that anyone can check in under a
second once the verifier is built, without the weights and without a GPU. Today's fast proofs of inference
come from provers built for the operations of neural networks ([prior art](docs/03-prior-art.md)). I wanted to
know what it costs to go the other way: treat the model as an ordinary program,
prove it in a zkVM that proves any program, and find the smallest change that makes the cost bearable. This
repository is that measurement, with every number graded and every run recorded.

## Check a real proof yourself

Two proofs of the full request, one per model, are published with the release `v0.1.0`, about 1.3 MB each. You
need Rust, Python 3 and curl. No GPU, no weights, no SP1 toolchain.

```sh
git clone https://github.com/darshankabariya/zkvm-inference.git
cd zkvm-inference
git checkout v0.1.0          # a proof verifies only against the program that made it
scripts/verify-release.sh    # downloads both proofs, checks their SHA-256, builds the two verifiers, verifies
```

The script ends with `BOTH PROOFS VERIFIED, 10 CHANGED CASES REFUSED FOR EACH`: after each proof is accepted, it
changes one thing at a time (a prompt token, a reply token, the model commitment, one bit of the proof) and
requires the verifier to refuse each copy for its reason. In a fresh clone on an Apple M4 Pro laptop it took
42.50 s, of which 22.19 s and 17.94 s built the two verifiers and 0.55 s and 0.38 s verified the two proofs
(measured, one run, with the Rust crates already downloaded; [record](research/runs/M11-exit-test.md)).

```
bbc4fb706bdd59bcca8702a4d243aa4f111bc6786826526e4087581e1fac9b35  gpt2-124m-512x512.proof
47e5e4e01c070e2e2271a72d464a335289c452d81c0957b0caaa5b75e52d54c8  gemma3-270m-512x512.proof
```

`VERIFIED` means that SP1's verifier accepts the proof for the recorded program, and that the public values are
the claim: this model commitment, this prompt, this reply. A refusal shows that one change was refused, and
nothing about changes that were not tried. The Gemma proof holds no weight of the model; the notice that goes
with it is in [`release/v0.1.0/NOTES.md`](release/v0.1.0/NOTES.md).

## The idea: check the matrix products, do not compute them

Almost all the work of a transformer is matrix products: 97.26 % of the cycles when GPT-2 124M ran as plain
code inside the zkVM on 16 + 16 tokens (cycles measured, share derived). Proving every multiply-add one by one is what makes a
zkVM slow at this. So the program inside the zkVM does not compute them.

<p align="center">
  <img src="docs/figures/how-a-reply-is-proved.svg" width="100%"
       alt="How one reply is proved. The untrusted host runs the integer model natively and writes down every matrix product as a hint. The guest program in SP1's zkVM requires the weights file to hash to the published commitment, hashes all hints and derives its challenges from that hash, checks every hinted product by a projection onto the challenges, and computes the rest. One proof of about 1.3 MB goes to a verifier on a laptop, which answers VERIFIED or REFUSED with the reason.">
</p>

<p align="center">
  <img src="docs/figures/the-check.svg" width="100%"
       alt="Checking one matrix product instead of computing it. Computed: m times n multiply-adds for every token position. Checked: once per matrix v = r W, then per position r y = v x, which is m plus n multiply-accumulates. Every check is made twice, in the integers modulo 2^61 - 1. No security claim.">
</p>

The check is a variant of Freivalds' check, from 1977. In Freivalds' check a verifier picks the random vector;
here the guest derives it from a hash of all the hints, and whether that keeps what the original guarantees is
an open question behind "no security claim". As built, every check is made twice, with two challenge vectors,
in the integers modulo 2^61 - 1 ([`specs/SPEC-0002-checked-matmul.md`](specs/SPEC-0002-checked-matmul.md), a
draft). The zkVM itself, SP1, is not changed: the check is a library inside the guest program. On a request of
16 + 16 tokens the program that checks took 7.40 times fewer cycles than the same program computing the products
(derived from measured runs). None of these ideas is new
([`docs/03-prior-art.md`](docs/03-prior-art.md)); what this repository adds is a built and measured version on a
general-purpose zkVM, for two real models.

## Four stages

The yardstick is public: the "cost vs serving" multiple of the
[inference-proofs benchmark](https://inferenceproofs.ai/checks), on a request of 512 prompt and 512 reply
tokens. The question is how close a general-purpose zkVM can get to 1,000 to 10,000 times serving
([`docs/00-question.md`](docs/00-question.md)). The newest proof of GPT-2 124M is 8.0 times above the upper
end of that range, and that of Gemma 3 270M 12.0 times (derived).

- [x] **Stage 1: the whole model as ordinary code in the zkVM.** The baseline. GPT-2 124M ran this way on
  16 + 16 tokens: 24,147,804,228 cycles (measured), with the native integers bit for bit. The full request was
  never run this way or proved: it projects to 46 to 69 hours of proving on one L40S, 5.38 x 10^6 to
  7.99 x 10^6 times serving (projected; `python3 -I model/serving.py --design1` prints the assumptions).
- [x] **Stage 2: check the matrix products, and keep the GPU busy.** Both models proved on the full request:
  GPT-2 124M at 2.05 x 10^5 times serving, then 1.51 x 10^5 with cheaper digests and tuned code, then
  8.02 x 10^4 on a machine with more CPUs and eight of SP1's core workers; Gemma 3 270M at 1.20 x 10^5 (proving
  times measured, one proof each; multiples derived).
- [ ] **Stage 3: an inner-product precompile in the zkVM, and better compatibility with different models.**
  Planned. Not estimated yet: no script re-bases the earlier rough estimate on the measured proofs.
- [ ] **Stage 4: a tensor unit, with matrix multiplication over weights kept in committed memory outside the
  VM.** Research. Not estimated yet, for the same reason: the early figures of
  [`docs/02-designs.md`](docs/02-designs.md) for stages 3 and 4 are for Llama 3.1 8B at published prover rates
  and were made before anything was proved.

<p align="center">
  <img src="docs/figures/stages.svg" width="100%"
       alt="The stages on one logarithmic scale of the multiple of serving cost. The target is 10^3 to 10^4. Stage 1, GPT-2 124M, projected: 5.38 x 10^6 to 7.99 x 10^6. Stage 2, GPT-2 124M, derived: 2.05 x 10^5, then 1.51 x 10^5, then 8.02 x 10^4. Stage 2, Gemma 3 270M, derived: 1.20 x 10^5. Stages 3 and 4: not estimated yet.">
</p>

| Stage 2, the full request on one L40S | Proving | Times serving | Grade |
|---|---|---|---|
| GPT-2 124M, the first proof | 6,358.076 s | 2.05 x 10^5 | measured, one proof; multiple derived |
| GPT-2 124M, the hints hashed with Poseidon2 and the code tuned | 4,673.533 s | 1.51 x 10^5 | the same |
| GPT-2 124M, a machine with more CPUs and eight of SP1's core workers | **2,484.701 s** | **8.02 x 10^4** | the same |
| Gemma 3 270M, the settings of the row above, another machine | **5,254.337 s** | **1.20 x 10^5** | the same |

## Works with

| | | State |
|---|---|---|
| Models | GPT-2 124M | done: full request proved and verified |
| | Gemma 3 270M | done: full request proved and verified |
| | another model | not yet: it is a new guest program, see below |
| Proving hardware | one NVIDIA GPU, with SP1's CUDA prover | done: both full requests, on one L40S each |
| | CPU | shown on small models only: a synthetic model of each architecture, 37.281 s and 36.074 s of proving on the laptop (measured; this says nothing about the real models) |
| | other GPUs, several GPUs | not yet |
| Verifying hardware | a laptop, arm64 macOS | done |
| | Linux, x86-64 | done: each proof was also verified on the machine that made it |
| zkVM | SP1 6.10.0, unmodified | done |
| | a second zkVM | not yet |

A new model must supply three things: an integer specification, a converter from its published weights, and a
guest program that hands every matrix product to the check. It does not work for any model today; two are built.
The steps, written from what the second model needed: [`ADDING-A-MODEL.md`](ADDING-A-MODEL.md).

**"A new model is a new program, not a new prover"** was the claim under test when the second model was added.
What git counts for it (`python3 -I model/m10_touched.py`):

| Part | Changed for Gemma 3 270M |
|---|---|
| SP1, the claim format, the verifier's code, GPT-2's guest program | nothing (the verifier's lockfile gained one package, which only its tests reach) |
| The check (`crates/check`) | 154 lines added in three files, none changed or removed |
| The first model's crate (`crates/model`) | 53 lines added in two files, none changed or removed |
| New: a specification, a model crate, a guest program, a build of the verifier with the new program's key | yes |
| The host side of the prover (`crates/host`, `crates/sp1`) | changed: the commands choose the program by the weights file |

So the claim held for SP1, the claim format and the verifier's code, and not in its strict form for the check,
which had sized its work from the first model.

## Run it

**I only have a laptop.** Verify the two published proofs (above). Then, after the set-up of
[`BUILDING.md`](BUILDING.md): `scripts/test-all.sh --quick` runs every test that needs no download, both guest
programs in SP1's executor included. The same file has the commands that run a real model in the executor with
every product checked, and that prove a small synthetic model with SP1's CPU prover and verify it.

**I have an NVIDIA GPU.** Prove a full request: [`INTEGRATION.md`](INTEGRATION.md) has what goes in, the
commands, what the machine needs, and what came out here: 0.69 GPU-hours for GPT-2 124M and 1.46 GPU-hours for
Gemma 3 270M (derived from the one proof of each).

**I want to add a model.** [`ADDING-A-MODEL.md`](ADDING-A-MODEL.md).

## Why you might not want this yet

- **No security claim.** The specifications are drafts that nobody else has reviewed, and the code is
  unaudited. The tests show that honest inputs pass and that each change they tried was refused, nothing more.
- **No zero knowledge.** The verifier needs only the model commitment and never sees the weights, but the proof
  was not built to hide them, and nothing here claims that it reveals nothing about them
  ([`plan/DECISIONS.md`](plan/DECISIONS.md), P-6, open).
- **Slow.** Proving costs about 10^5 times serving: a reply served in 0.03 to 0.04 GPU-seconds at full load
  took 41 to 88 minutes to prove (derived).
- **GPU proving on NVIDIA only**, measured on one card, one proof per row.
- **Two models so far**, both small, and only greedy replies. What is proved is an integer version of each
  model, which picks the float model's top token at 98.13 % (GPT-2 124M) and 95.85 % (Gemma 3 270M) of the
  positions of 20 short prompts (counts measured, percentages derived).
- **Not a service.** No queue, no batching, no serving of the integer model at speed.

## Roadmap

Reviewed 28 Nov 2026. This is a summary of [`plan/ROADMAP.md`](plan/ROADMAP.md), which has each item's reason
and what would move it.

| Stage | State | Next |
|---|---|---|
| 1. The whole model as code | done, kept as the baseline | nothing |
| 2. Check the products, keep the GPU busy | done for two models; its last items come before the first release, and two of them are built and measured in the zkVM's executor, not yet proved | the proofs of the two built items on a GPU: several requests per proof, and the check's pass over a weight matrix in an order that reuses memory; the patch of SP1's GPU server that its source suggests, written and not yet run; both models proved on one machine; later, the weights hashed with Poseidon2 |
| 3. An inner-product precompile; easier models | planned | cost the precompile on paper, then build it; a third architecture of another family; fewer steps to add a model |
| 4. A tensor unit, weights outside the VM | research | the design note on where tensors live; larger models, one layer per proof |
| Across the stages | open | the soundness argument read by someone else; the fidelity measure; a listing on the inference-proofs benchmark; a second zkVM |

## Related work

Named without ranking; each was built for a different trade.

- **[DeepProve](https://github.com/Lagrange-Labs/deep-prove)** is a purpose-built prover for neural networks
  (sumcheck and GKR). Its README lists GPT-2, Gemma 3 and Llama 2 as proved end to end, in minutes on a CPU
  server (asserted by that README, read 27 Nov 2026; not reproduced here, and on another request shape).
- **[EZKL](https://github.com/zkonduit/ezkl)** and other operation libraries prove models built from the
  operations they support; an operation that a library lacks needs new prover code (how such libraries work in
  general; of EZKL, only its use of the same check was looked at here).
- **The zkVMs** (SP1, OpenVM, RISC Zero, ZisK, ZKsync Airbender, Jolt) prove any program. This repository runs
  on SP1 and changes nothing in it.

This repository's choice is a general-purpose zkVM with the model as a program. That is a design choice with a
cost, stated above: the proofs here take far longer than the times that a purpose-built prover reports for
itself, on other hardware and another request shape.

## Read more

| To find | Read |
|---|---|
| Every measured table, run by run | [`RESULTS.md`](RESULTS.md) |
| How an operator would use it; what is and is not proved | [`INTEGRATION.md`](INTEGRATION.md) |
| Set-up, tests, how to reproduce each number | [`BUILDING.md`](BUILDING.md) |
| How to add a model | [`ADDING-A-MODEL.md`](ADDING-A-MODEL.md) |
| The research: question, baseline, designs, prior art, open questions | [`docs/README.md`](docs/README.md), [`docs/FAQ.md`](docs/FAQ.md) |
| What a proof states; the check; the two integer models (all drafts) | [`specs/`](specs/) |
| The code | [`crates/README.md`](crates/README.md) |
| The plan, the decisions, what was done day by day | [`plan/ROADMAP.md`](plan/ROADMAP.md), [`plan/DECISIONS.md`](plan/DECISIONS.md), [`research/log.md`](research/log.md) |

## How numbers are graded, and how to report an error

- **measured**: a run with a public method, by a named party, or a count read from source code or compiler
  output at a named commit.
- **derived**: computed here from cited inputs; the arithmetic is in `model/`.
- **projected**: an estimate of something that does not exist yet.
- **asserted**: a project reporting on its own system, including self-reported leaderboard entries.

A derived number is never presented as measured. `python3 -I model/public.py --check` derives the figures of
this page about the two models from the records and requires each to stand here as printed. If a number is wrong, or does not
match its record, please open an issue with the file, the number and what you got instead:
[`CONTRIBUTING.md`](CONTRIBUTING.md).

## The models and their terms

- **GPT-2 124M** was released by OpenAI under its
  [Modified MIT License](https://github.com/openai/gpt-2/blob/9b63575ef42771a015060c964af2c3da4cf7c8ab/LICENSE).
- **Gemma 3 270M** is Google's model, released under the [Gemma Terms of Use](https://ai.google.dev/gemma/terms)
  and the [Gemma Prohibited Use Policy](https://ai.google.dev/gemma/prohibited_use_policy).
  `scripts/m10-setup.sh` downloads it, and whoever runs that script is bound by those terms.

No weights, tokenizer or integer weights file of either model is in this repository. Naming a model here says
which model was proved, and suggests no endorsement by its maker.

## Credit and licence

This work rests on public material from many projects: the inference-proofs benchmark, the zkVM teams, the
Ethereum Foundation's zkEVM benchmark runs, ethproofs, the stele and tessera design documents, OpenAI's GPT-2
and Google's Gemma 3 as hosted on Hugging Face, and the published work on integer-only inference. The full
list, with links and dates: [`docs/06-sources.md`](docs/06-sources.md).

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or [MIT license](LICENSE-MIT), at your
option. The models keep their own terms.
