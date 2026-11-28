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
| GPT-2 124M (OpenAI) | 512 prompt + 512 reply tokens | **3,185.269 s** | one rented NVIDIA L40S | 1,276,763 bytes | a laptop, no GPU, in 0.34 s | **9.93 x 10^4** times | time and size measured, one proof; multiple derived | [both](research/runs/M12-exit-test.md) |
| Gemma 3 270M (Google) | 512 prompt + 512 reply tokens | **5,627.036 s** | the same machine | 1,276,765 bytes | a laptop, no GPU, in 0.43 s | **1.27 x 10^5** times | time and size measured, one proof; multiple derived | [both](research/runs/M12-exit-test.md) |

"Cost against serving" is the GPU time to prove one reply over the GPU time to serve it: one L40S proving
against the same L40S serving with vLLM, serving not tuned, the float model served and the integer model
proved, one request proved alone. What is proved is an integer version of each model, which agrees with the
float model's top token at 98.13 % and 95.85 % of the positions of 20 short prompts (counts measured,
percentages derived). The two rows differ in the model and the program, so they are not a comparison of one
thing changed. These are measurements of this repository's own programs, not a benchmark of SP1 or of the card.

These two are the newest proofs, the ones published with the release, and not the fastest. An earlier program
proved GPT-2 124M's full request in 2,484.701 s on another rented machine, 8.02 x 10^4 times serving, and
Gemma 3 270M's in 5,254.337 s on a third, 1.20 x 10^5 times (measured; multiples derived). The machine of the
table proved those earlier programs 1.328 times as long (GPT-2 124M) and 1.191 times as long (Gemma 3 270M)
as their machines had, on a short request with the same settings (derived, one proof on each), and it served
at nearly the earlier speed, so its multiples are higher although its programs are cheaper.

**The two proofs of the table were made with a patched build of SP1's GPU server**, the process that drives
the card: [`patches/`](patches/) holds the patch, which changes when a piece of the proof asks for the card. It
is not SP1's code and Succinct Labs has not reviewed it; it made no difference that one run could show
(0.996 times the time of the released server). The zkVM, its proof system and its verifier are SP1's own,
unchanged. Every table, with its record: [`RESULTS.md`](RESULTS.md).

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
39.69 s, of which 20.34 s and 16.78 s built the two verifiers and 0.34 s and 0.43 s verified the two proofs
(measured, one run, with the Rust crates already downloaded; [record](research/runs/M12-exit-test.md)).

```
3744e4d86eafa7e5bfe9325c4b2c4260ba943afb60352838819c1f4b9db3bac2  gpt2-124m-512x512.proof
fae2bb09796ea87873b5720d1ca2867dcaa7e3db2405891d114d73a6264c5d50  gemma3-270m-512x512.proof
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
([`docs/00-question.md`](docs/00-question.md)). The newest proof of GPT-2 124M is 9.9 times above the upper
end of that range, and that of Gemma 3 270M 12.7 times (derived; both made with the patched build of SP1's
GPU server described under the first table).

- [x] **Stage 1: the whole model as ordinary code in the zkVM.** The baseline. GPT-2 124M ran this way on
  16 + 16 tokens: 24,147,804,228 cycles (measured), with the native integers bit for bit. The full request was
  never run this way or proved: it projects to 46 to 69 hours of proving on one L40S, 5.38 x 10^6 to
  7.99 x 10^6 times serving (projected; `python3 -I model/serving.py --design1` prints the assumptions).
- [x] **Stage 2: check the matrix products, and keep the GPU busy.** Both models proved on the full request:
  GPT-2 124M at 2.05 x 10^5 times serving, then 1.51 x 10^5 with cheaper digests and tuned code, then
  8.02 x 10^4 on a machine with more CPUs and eight of SP1's core workers; Gemma 3 270M at 1.20 x 10^5; and
  then both on one machine, a slower one, with the last changes of this stage and a patched build of SP1's
  GPU server, at 9.93 x 10^4 and 1.27 x 10^5 (proving times measured, one proof each; multiples derived). What those last changes did is
  under the table below.
- [ ] **Stage 3: an inner-product precompile in the zkVM, and better compatibility with different models.**
  Planned. Not estimated yet: no script re-bases the earlier rough estimate on the measured proofs.
- [ ] **Stage 4: a tensor unit, with matrix multiplication over weights kept in committed memory outside the
  VM.** Research. Not estimated yet, for the same reason: the early figures of
  [`docs/02-designs.md`](docs/02-designs.md) for stages 3 and 4 are for Llama 3.1 8B at published prover rates
  and were made before anything was proved.

<p align="center">
  <img src="docs/figures/stages.svg" width="100%"
       alt="The stages on one logarithmic scale of the multiple of serving cost. The target is 10^3 to 10^4. Stage 1, GPT-2 124M, projected: 5.38 x 10^6 to 7.99 x 10^6. Stage 2, GPT-2 124M, derived: 2.05 x 10^5, then 1.51 x 10^5, then 8.02 x 10^4, then 9.93 x 10^4. Stage 2, Gemma 3 270M, derived: 1.20 x 10^5, then 1.27 x 10^5. The last of each model was proved on the machine of both, a slower one than the earlier ones, with a patched build of SP1's GPU server. Stages 3 and 4: not estimated yet.">
</p>

| Stage 2, the full request on one L40S | Proving | Times serving | Grade |
|---|---|---|---|
| GPT-2 124M, the first proof | 6,358.076 s | 2.05 x 10^5 | measured, one proof; multiple derived |
| GPT-2 124M, the hints hashed with Poseidon2 and the code tuned | 4,673.533 s | 1.51 x 10^5 | the same |
| GPT-2 124M, a machine with more CPUs and eight of SP1's core workers | 2,484.701 s | 8.02 x 10^4 | the same |
| Gemma 3 270M, the settings of the row above, another machine | 5,254.337 s | 1.20 x 10^5 | the same |
| GPT-2 124M, the check's pass over the weights in blocks, another machine, SP1's GPU server patched | **3,185.269 s** | **9.93 x 10^4** | the same |
| Gemma 3 270M, the same changes, machine and server as the row above | **5,627.036 s** | **1.27 x 10^5** | the same |

The last two rows are of new programs on a slower machine, so their times are not set against the rows above
them as they stand. What the last changes of this stage did was measured on that one machine, on a short
request of 16 + 16 tokens, one proof of each:

| On one machine, 16 + 16 tokens | GPT-2 124M | Gemma 3 270M | Grade |
|---|---|---|---|
| The program before, proved again (the control) | 567.112 s | 1,652.159 s | measured |
| That machine beside the machines of the earlier proofs, same program and settings | 1.328 times as long | 1.191 times as long | derived |
| The new programs: the check's pass over a weight matrix in blocks of rows, and a claim that may hold several requests | 540.375 s, 0.953 times the time; 559 shards against 594 | 1,165.405 s, 0.705 times the time; 1,230 shards against 1,873 | times measured; shards counted; ratios derived |
| The new programs with the patched GPU server | 536.780 s | 1,162.088 s | measured |
| SP1's GPU server with this repository's patch, both models together | 0.996 times the time of the released server | | derived from four proofs |
| Eight requests in one proof, the patched GPU server, per request of a batch | 879.427 s, so 109.928 s per request, 4.88 times cheaper than the one of the row above | 1,974.469 s, so 246.809 s per request, 4.71 times cheaper than the one of the row above | times measured; per request and ratios derived |

- **The pass in blocks** was made for the model with the large vocabulary: SP1 cuts a run into shards and
  charges a shard for each word of memory it touches the first time, and the old pass, column after column
  over a matrix of 262,144 rows, met new words at every step. The new programs hold both changes, and no
  program with one of them alone was proved.
- **The patched GPU server** made no difference that one run of each can show: with eight of SP1's core
  workers the card was already claimed 98 % to 99 % of the time.
- **Several requests in one proof** share what a proof pays once: the hash of the weights file and the pass
  over every weight matrix. That is most of a short request and little of a long one: for two full requests
  in one run the zkVM's executor counts 1.11 (GPT-2 124M) and 1.12 (Gemma 3 270M) times less prover gas per
  request (derived from measured runs; not proved). A proof of several requests states nothing about requests
  that are not in it, and the multiples of this page are of one request proved alone.

## Works with

| | | State |
|---|---|---|
| Models | GPT-2 124M | done: full request proved and verified |
| | Gemma 3 270M | done: full request proved and verified |
| | another model | not yet: it is a new guest program, see below |
| Proving hardware | one NVIDIA GPU, with SP1's CUDA prover | done: both full requests, on one L40S |
| | CPU | shown on small models only: a synthetic model of each architecture, 36.684 s and 36.611 s of proving on the laptop (measured; this says nothing about the real models) |
| | other GPUs, several GPUs | not yet |
| Verifying hardware | a laptop, arm64 macOS | done |
| | Linux, x86-64 | done: each proof was also verified on the machine that made it |
| zkVM | SP1 6.10.0, unmodified (its GPU server, outside the zkVM, was patched for the newest proofs; see under the first table) | done |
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
commands, what the machine needs, and what came out here: 0.88 GPU-hours for GPT-2 124M and 1.56 GPU-hours for
Gemma 3 270M (derived from the newest proof of each, made with the patched GPU server).

**I want to add a model.** [`ADDING-A-MODEL.md`](ADDING-A-MODEL.md).

## Why you might not want this yet

- **No security claim.** The specifications are drafts that nobody else has reviewed, and the code is
  unaudited. The tests show that honest inputs pass and that each change they tried was refused, nothing more.
- **No zero knowledge.** The verifier needs only the model commitment and never sees the weights, but the proof
  was not built to hide them, and nothing here claims that it reveals nothing about them
  ([`plan/DECISIONS.md`](plan/DECISIONS.md), P-6, open).
- **Slow.** Proving costs about 10^5 times serving: a reply served in 0.03 to 0.04 GPU-seconds at full load
  took 53 to 94 minutes to prove (derived; the newest proofs, made with the patched GPU server).
- **GPU proving on NVIDIA only**, measured on one card, one proof per row.
- **Two models so far**, both small, and only greedy replies. What is proved is an integer version of each
  model, which picks the float model's top token at 98.13 % (GPT-2 124M) and 95.85 % (Gemma 3 270M) of the
  positions of 20 short prompts (counts measured, percentages derived).
- **Not a service.** No queue, nothing that collects requests into a proof, no serving of the integer model
  at speed.

## Roadmap

Reviewed 28 Nov 2026. This is a summary of [`plan/ROADMAP.md`](plan/ROADMAP.md), which has each item's reason
and what would move it.

| Stage | State | Next |
|---|---|---|
| 1. The whole model as code | done, kept as the baseline | nothing |
| 2. Check the products, keep the GPU busy | done for two models, its last items proved and measured: several requests per proof, the check's pass over a weight matrix in blocks, a patch of SP1's GPU server (no gain measured), both models on one machine | later: find out why the last machine proved more slowly than the earlier ones, and prove on a better one; the weights hashed with Poseidon2 |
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
  on SP1 and changes nothing in its zkVM, its proof system or its verifier. The one change to SP1's code is a
  patch to its GPU server, the process that feeds the card while a proof is made: a piece of the proof asks
  for the card only when its inputs are ready on the CPU. The two newest proofs of the full request and the
  proofs of eight requests were made with that build; it is not SP1's code, Succinct Labs has not reviewed
  it, and against the released server it showed no gain.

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
