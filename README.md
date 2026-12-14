# zkvm-inference

zkvm-inference is a tool for verifiable inference: it proves that a language model gave this reply to this
prompt, and a laptop with no GPU can verify the proof. The model runs as an ordinary program in a general-purpose
zkVM, so the aim is one tool for any model rather than one prover per model. Two models are proved end to end so
far, GPT-2 124M and Gemma 3 270M, each as an integer version of the model. A second design, build B, proves the
model's tensor work beside the zkVM and has a program inside the zkVM verify that proof; it is built for GPT-2 124M.

**Research code: two models proved end to end; no security claim yet.**

New to verifiable inference? [Read the introduction](https://darshankabariya.github.io/zkvm-inference/blog/): what a proof states, how provers are built, and how this one works, with small demos.

<p align="center">
  <img src="docs/figures/one-prover.svg" width="100%"
       alt="One prover, swappable ends. Shared by both models: the request, SP1's RISC-V zkVM, unmodified, the check of every matrix product inside it, one proof, and the verifier on a laptop with no GPU. Swapped: the model (GPT-2 124M, Gemma 3 270M, or your model), which brings its own guest program, and the proving hardware (a CPU for testing, on small synthetic models; an NVIDIA GPU for the real models, both full requests on one L40S).">
</p>

| Model | Tokens (prompt + reply) | Proving time | Proved on | Proof size | Verify time (laptop, no GPU) | Cost vs serving | Fidelity | Record |
|---|---|---|---|---|---|---|---|---|
| GPT-2 124M (OpenAI), build B | 512 + 512 | **66.6 s** | NVIDIA H200 | 1.28 MB | 0.03 s, the verify call alone | **4,821x**; 4,895x over serving on the same machine, in 32-bit floats | 98.13 % | [GPT-2, build B](research/runs/M34-h200.md) |
| Gemma 3 270M (Google), build B | 512 + 512 | **121.1 s** | NVIDIA H200 | 1.28 MB | 0.04 s, the verify call alone | **6,195x** over serving on the same machine, in bfloat16 | 95.85 % | [three models, build B](research/runs/M32-h200.md) |
| Llama 3.2 1B (Meta), build B | 512 + 512 | **204.3 s** | NVIDIA H200 | 1.28 MB | 0.03 s, the verify call alone | **12,665x** over serving on the same machine, in bfloat16 | 96.88 % | [three models, build B](research/runs/M32-h200.md) |
| GPT-2 124M (OpenAI), first design | 512 + 512 | **41.4 min** | NVIDIA L40S | 1.28 MB | 0.55 s | **80,200x** | 98.13 % | [GPT-2](research/runs/M9-exit-test.md) |
| Gemma 3 270M (Google), first design | 512 + 512 | **72.3 min** | NVIDIA L40S | 1.28 MB | 0.36 s | **111,000x** | 95.85 % | [Gemma 3](research/runs/M12-full-requests.md) |

Times and sizes are measured, one proof each; cost vs serving and fidelity are derived.

- **Cost vs serving** is the multiple of the [inference-proofs benchmark](https://inferenceproofs.ai/checks): GPU time
  to prove one reply over GPU time to serve it. Build B's GPT-2 row is on one H200, the card the benchmark serves on,
  and divides by the benchmark's serving time for it, 0.013806 GPU-seconds a reply, of its run of 9 Dec 2026 in 32-bit
  floats (asserted: the benchmark's figure, not reproduced here; until that run it was 0.010218, of a run in
  bfloat16); beside it, the multiple over serving measured on the same machine in 32-bit floats, the benchmark's way,
  0.013596 GPU-seconds (vLLM 0.32.0 from the benchmark's image, and its ladder of concurrency, whose top rung, 2,048
  requests at once, did not run: vLLM's server takes at most 1,024 prompts a request). Build B's rows of Gemma 3 270M
  and Llama 3.2 1B were proved on another H200 on 12 Dec 2026 and divide by
  serving measured on that machine in bfloat16, 0.019542 and 0.016132 GPU-seconds; no serving time of the benchmark's is
  used for them. The first design's rows were proved on an L40S and divide by serving measured on an L40S. Serving is
  vLLM at full load, not tuned, which flatters the multiple; proving is one request alone, without its set-up, done
  once: SP1's key, about 12 s, and the commitment of the weights, from 19 s for GPT-2 124M to 105 s for Llama 3.2 1B on
  that H200. The target is 10,000x or less: see [Where it stands](#where-it-stands-and-what-is-next).
- **Verify time** is SP1's verify call alone for build B's row, and the first run of the newly built verifier for
  the first design's: both on the same laptop, not one measure.
- **Fidelity** is this repository's measure, not the benchmark's. What is proved is an integer version of
  each model, and what is served is the usual float model; fidelity is how often the integer model picks the
  float model's top token, over the positions of 20 short prompts. Both designs prove the same integer GPT-2 124M.
- **The rows are not a comparison**: they differ in design, model, program, machine and serving time. They measure
  this repository's programs, not SP1 or the card.

The first three rows are build B's: GPT-2 124M's proof of 13 Dec 2026, the first on a GPU of the program recorded
that day, and the first full requests of Gemma 3 270M and Llama 3.2 1B, one proof each, on the H200 of 12 Dec 2026,
with the program before it. The two others, the first
design's proofs with the lowest multiple of each model, stay as history; so do build B's runs on an L40S. Every
proof, with its record, is in [`RESULTS.md`](RESULTS.md).

**What these numbers do not show:**

- **That the proofs are sound.** No security claim is made: the argument for the checks of either design is not
  written. `VERIFIED` means that SP1's verifier accepts the proof for the recorded program and that its public
  values are the claim. What a proof of build B rests on, and what its reader still trusts, is in
  [`SECURITY.md`](SECURITY.md#what-a-proof-of-build-b-rests-on).
- **A spread.** Each figure is of one run. Rented machines differ; each record has a control run.
- **Tuned serving.** Serving used vLLM's defaults, with the benchmark's options and ladder for GPT-2 124M, and
  nothing was tuned: the GPU was 65.5 % in use on average over GPT-2 124M's ladder, every rung included, and
  17.6 % and 49.2 % while Gemma 3 270M and Llama 3.2 1B were served on the machine of their proofs (derived, over the
  samples with memory in use). A tuned set-up could serve faster, which would raise the multiple of the same proof.
- **The served model.** The usual float model is served; its integer version is proved. On the benchmark's own
  fidelity check, as this repository reads it, GPT-2 124M's integer replies pass and are rated "Mostly met", not
  the top rating ([record](research/runs/fidelity-gate.md)).
- **Batches.** Every multiple is of one request proved alone.
- **Other models.** Build B's multiples of Gemma 3 270M and Llama 3.2 1B are over serving on the same machine only,
  in bfloat16, and of the program before 13 Dec 2026, which their proofs verify with at commit `61a87bc`. Llama 3.2
  1B's is above the target. Llama 3.1 8B is not proved.
- **A forecast.** The plan of 8 Dec 2026 worked out multiples for this work as a direction (projected,
  [`plan/ROADMAP.md`](plan/ROADMAP.md)); the measured figures above are not set against them.

## The problem, and our approach

A user who calls a model through an API gets an answer and no evidence behind it. The provider could swap in
another model, or a smaller and cheaper one, and still charge for the one asked for. Verifiable inference answers
this with a proof: a file of about 1.3 MB that names the model (by a commitment to its weights), the prompt and
the reply. Anyone can check it in under a second, without the weights or a GPU, once the verifier is built.

Several teams build such provers, among them Anthropic's [FlashProve](https://github.com/anthropics/FlashProve),
[SASH](https://github.com/sg-ai-safety-hub/zk-inference-prover) and Lagrange's
[DeepProve](https://github.com/Lagrange-Labs/deep-prove); FlashProve and SASH are the two systems on the
[inference-proofs benchmark](https://inferenceproofs.ai/checks). They are built for the operations of neural
networks, which makes them fast, but in general a model with an operation they lack needs new prover code
([prior art](docs/03-prior-art.md)).

zkvm-inference is general purpose instead. The future is many models: one organisation may call several, from
data centres and resellers alike, and a prover per model is one more system to integrate and trust each time.
Here the model is just a program, and an unchanged zkVM, [SP1](https://github.com/succinctlabs/sp1), proves it.
With the first design, a new model is a new program, not a new prover. Two are proved so far, GPT-2 124M and
Gemma 3 270M; adding the second added lines to the shared code and changed no existing line.
[`ADDING-A-MODEL.md`](ADDING-A-MODEL.md) says what that took, and what a third takes.

The price of generality is speed. With the first design a proof costs 80,200x and 111,000x the GPU time of serving
the reply; the target is 10,000x or less. Build B gives up part of that generality for speed: this project's own
prover proves the model's tensor work beside the zkVM, and the program in the zkVM only verifies that proof. Its
prover and that program are written for GPT-2's operations, so a new model needs its own there. With it GPT-2
124M's proof costs 4,821x on one H200, over the benchmark's serving time for that card.
[Where it stands](#where-it-stands-and-what-is-next) shows how far each stage has come, and what is next.

Not every reply needs a proof. The plan is spot checks: the user keeps every reply and each day asks for proofs
of a few, picked at random after serving. A provider that cheats on part of its traffic is then likely to be
caught, for the cost of a few proofs a day. This is a plan, not a result, and no security claim: it needs the
provider to serve the exact integer model that is proved, since a proof covers only that model's reply, and
serving it at speed has not been tried ([`INTEGRATION.md`](INTEGRATION.md#what-one-could-do-with-it-today)).

The proofs themselves can be checked today: the next section verifies three on a laptop.

## Check a real proof yourself

The release `v0.1.0` carries two real proofs of the full request, one per model: the newest of each, made with
SP1 as released ([`INTEGRATION.md`](INTEGRATION.md#what-it-cost-here) has their proving times). Checking them
needs Rust, Python 3 and curl. No GPU, no weights, no SP1 toolchain.

```sh
git clone https://github.com/darshankabariya/zkvm-inference.git
cd zkvm-inference
git checkout v0.1.0          # a proof verifies only against the program that made it
scripts/verify-release.sh    # downloads both proofs, checks their SHA-256, builds both verifiers, verifies
# last line: BOTH PROOFS VERIFIED, 10 CHANGED CASES REFUSED FOR EACH
```

The two proofs, 1,276,763 bytes and 1,276,765 bytes:

```
9b636aebcd9208aa7aec76850eccae609689b89a5ed6b8aad7bf29b92b2e7e85  gpt2-124m-512x512.proof
e4ef2bc879fbcaf3aca70e2c137fe5aa87ae9e0d83d37d842488f2160ee3c1c5  gemma3-270m-512x512.proof
```

After each proof passes, the script changes one thing at a time (a prompt token, a reply token, the model
commitment, one bit of the proof) and requires the verifier to refuse every copy for its reason. On an Apple
M4 Pro laptop, in a fresh clone, the whole run took 39.51 s: 19.86 s and 17.23 s to build the two verifiers,
0.36 s and 0.36 s to verify the proofs (measured, one run, Rust crates already downloaded;
[record](research/runs/M12-full-requests.md)).

`VERIFIED` means SP1's verifier accepts the proof for the recorded program, and its public values are the claim:
this model commitment, this prompt, this reply. A refusal shows only that one change was refused. The Gemma proof
holds none of the model's weights; its notice is in [`release/v0.1.0/NOTES.md`](release/v0.1.0/NOTES.md).

Build B's proof of GPT-2 124M, the same request, is to be published with the release `v0.2.0`, which is not made
yet: until it is, there is no tag `v0.2.0` and the commands below cannot download the proof. They need the same
tools, and no protoc:

```sh
git checkout v0.2.0          # build B's program
scripts/verify-release-b.sh  # downloads the proof, checks its SHA-256, builds the verifier, verifies
# last line: BUILD B'S PROOF VERIFIED, 9 CHANGED CASES REFUSED
```

The proof, 1,276,795 bytes, made on one H200 on 13 Dec 2026 ([record](research/runs/M34-h200.md)):

```
492416aac42ec150309a2ee47306c2c95707afb6c44735305910e4758b3ca4c0  gpt2-124m-512x512-build-b.proof
```

Its public values are the claim, which names the model by `R`, a commitment to the weights file, in place of the
file's SHA-256; then `C`, 32 bytes of the tensor proof; then the SHA-256 of GPT-2 124M's description, a text file
that gives the model's sizes and which operation of the prover's library each part of the model uses
([`descriptions/`](descriptions/README.md)). The proof does not tie the description to `R`, so the verifier compares
it too, and so must anyone who reads the public values another way ([`SPEC-0001`](specs/SPEC-0001-claim.md), section
10). Then the script changes one thing at a time, nine times (the proof, the request, `R` or the description it
expects), and requires each to be refused for its reason.

Build B's guest has been one program for every model a description names since 11 Dec 2026. It proves Gemma 3 270M
too, the integers of the first design's program for it, through a second template of the library for the decoders
whose queries and keys are rotated ([record](research/runs/M29-gemma3.md)), and Llama 3.2 1B, through that template
in Llama 3's form, with integers of its own ([`SPEC-0005`](specs/SPEC-0005-integer-llama3.md), a draft), its prover
reading the weights through the mapped file ([record](research/runs/M30-llama3.md)). On 12 Dec 2026 the program of
that day proved a full request of each of the three models on one H200; Gemma 3 270M's and Llama 3.2 1B's are rows of
the first table ([record](research/runs/M32-h200.md)). The program recorded since 13 Dec 2026, whose proof is above,
draws each coordinate of its challenges from three words of the transcript, in place of two, and has proofs of work
of 16 bits before the lookups' challenges and before each opening's queries ([record](research/runs/M33-fix.md)). The
verifier of `main` refuses the proofs of the programs before it as another program's: those of 12 Dec 2026 verify at
commit `61a87bc`, and GPT-2 124M's proof of 9 Dec 2026, which this section named until 13 Dec 2026, at commit
`a7ec9be`. Llama 3.1 8B comes next.

## How it works: check the products, do not compute them

Almost all the work of a transformer is matrix products: 97.26 % of the cycles when GPT-2 124M ran as plain code
in the zkVM, on 16 + 16 tokens (cycles measured, share derived). Proving them one multiply-add at a time is what
makes a zkVM slow, so the program in the zkVM does not compute them. The host computes every product outside and
hands the results in as hints; the program checks each one and computes only the rest.

<p align="center">
  <img src="docs/figures/how-a-reply-is-proved.svg" width="100%"
       alt="How one reply is proved. The untrusted host runs the integer model natively and writes down every matrix product as a hint. The guest program in SP1's zkVM requires the weights file to hash to the published commitment, hashes all hints and derives its challenges from that hash, checks every hinted product by a projection onto the challenges, and computes the rest. One proof of about 1.3 MB goes to a verifier on a laptop, which answers VERIFIED or REFUSED with the reason.">
</p>

<p align="center">
  <img src="docs/figures/the-check.svg" width="100%"
       alt="Checking one matrix product instead of computing it. Computed: m times n multiply-adds for every token position. Checked: once per matrix v = r W, then per position r y = v x, which is m plus n multiply-accumulates. Every check is made twice, in the integers modulo 2^61 - 1. No security claim.">
</p>

The check is a variant of Freivalds' check (1977): mix the result with random numbers and compare it with the
same mix of the inputs, far cheaper than redoing the product. In Freivalds' check the verifier picks the random
numbers; here the program derives them from a hash of all the hints, and whether that keeps the original
guarantee is open, hence no security claim ([`SPEC-0002`](specs/SPEC-0002-checked-matmul.md), a draft). SP1
itself is unchanged; the check is a library in the program. On 16 + 16 tokens, checking took 7.40 times fewer
cycles than computing (derived from measured runs). None of these ideas is new ([prior art](docs/03-prior-art.md));
what this repository adds is a built and measured version on a general-purpose zkVM, for two real models.

**Build B** moves all of the model's work out of the zkVM. This project's prover, on a GPU machine, commits to
every value of the forward pass (Merkle trees), proves the matrix products with sumchecks and the rest with lookup
arguments and zero-checks. A program inside the unchanged zkVM verifies that tensor proof, and SP1 proves that run,
so the verifier on the laptop still checks one SP1 proof ([`docs/07-stage4-build-b.md`](docs/07-stage4-build-b.md)).
Whether the tensor proof is sound is part of the argument not yet written.

## Where it stands, and what is next

The target is 10,000x or less. With the first design the best proofs are 8.0 times (GPT-2 124M) and 11.1 times (Gemma 3
270M) above it (derived). With build B, GPT-2 124M's proof on one H200 is under it over either serving time: 4,821x over
the benchmark's for an H200, which is asserted, and 4,895x over serving measured on the same machine in 32-bit floats,
the benchmark's way, untuned (derived). Over serving on the machine of their proofs, Gemma 3 270M's is under it,
6,195x, and Llama 3.2 1B's above it, 12,665x (derived). The work goes in four stages, numbered anew on 14 Dec 2026
(D-027): three done, and the fourth the next goal. The last column summarises [`plan/ROADMAP.md`](plan/ROADMAP.md),
reviewed 14 Dec 2026, which has the reasons.

| Stage | Where it stands | Next |
|---|---|---|
| **1. The whole model as plain code** in the zkVM | Done, kept as the baseline. One full request would take 46 to 69 hours to prove, 5,380,000x to 7,990,000x (GPT-2 124M, projected; never proved) | nothing |
| **2. Check the matrix products**, and keep the GPU busy | Done, for two models. First proof to best so far: GPT-2 124M 205,000x to 80,200x, Gemma 3 270M 120,000x to 111,000x (derived; one proof each, on different machines) | find out why one machine proves faster than another |
| **3. The tensor proof**, the weights outside the zkVM: build B | Done with milestones M33 and M34, for three models: a proof of the tensor work made beside the zkVM, which a program in the unchanged zkVM verifies. On one H200, from its first proof to the newest: 35,186x to 4,821x over the benchmark's serving time, which is asserted, and 4,895x over serving measured on the same machine in 32-bit floats, untuned (derived; one proof each, on different machines). Gemma 3 270M and Llama 3.2 1B on one H200: 6,195x and 12,665x over serving on the same machine, untuned (derived; one proof each). Its runs on an L40S are in `RESULTS.md` | publish its proof of 13 Dec 2026, of the program recorded that day, with the release `v0.2.0` |
| **4. The next goal** | Set on 14 Dec 2026: 1,000x for GPT-2 124M's full request; about 100 models through the general prover, Llama 3.1 8B first; a test environment in one container image (a proposal); larger models, Llama 3.1 8B's full request across GPUs, then mixture-of-experts models | the items of [`plan/ROADMAP.md`](plan/ROADMAP.md), "Now", each with a measurable "done" |

<p align="center">
  <img src="docs/figures/stages.svg" width="100%"
       alt="Where it stands, on one logarithmic scale of the multiple of serving cost; lower is better. The target is 10,000x or less. Stage 1, the whole model as plain code, done: 5,380,000x to 7,990,000x for GPT-2 124M, projected, never proved. Stage 2, check the matrix products, done for two models, from the first proof to the best so far: GPT-2 124M 205,000x to 80,200x, Gemma 3 270M 120,000x to 111,000x. Stage 3, an inner-product precompile, costed, not built: 63,800x and 80,500x at best, projected. Stage 4, a tensor unit, built for GPT-2 124M: on one H200, from its first proof to the newest, 35,186x to 4,821x over the benchmark's serving time for an H200, which is asserted, and 4,895x over serving measured on the same machine in 32-bit floats, untuned.">
</p>

The inner-product precompile in a fork of SP1, stage 3 until 14 Dec 2026, is dropped: costed, not built, 63,800x and
80,500x at best (projected, if proving time follows prover gas); a precompile stays one way to make SP1's step cheaper.
The figure numbers the stages as they were before that day: its stage 3 is the precompile, and its stage 4 build B.

With the first design, GPT-2 124M's best, 80,200x, is a proof of the program before the last changes, with its
serving time measured on another machine; its newest proof shows no gain. Every proof, with its machine, settings
and record, is in [`RESULTS.md`](RESULTS.md).

Not done yet, across all stages: an outside review of the specifications and the code, which is why nothing here
makes a security claim; zero knowledge, since the proof is not built to hide the weights; replies sampled with a
temperature, since only greedy replies are proved; proving on GPUs other than NVIDIA's; a listing on the
inference-proofs benchmark; and a second zkVM.

## Get involved

This is an open project, and it is early. Questions, ideas, reviews and pull requests are all welcome, and so is
a note from anyone working on the same problem with another prover. The way in is an
[issue](https://github.com/darshankabariya/zkvm-inference/issues): nothing needs to be finished first.

Where help counts most:

- **Review the check.** Its specification is a draft nobody else has read
  ([`SPEC-0002`](specs/SPEC-0002-checked-matmul.md)); a reviewed soundness argument is the largest missing piece.
- **Add a model.** A third architecture is the next test of "a new model is a new program"
  ([`ADDING-A-MODEL.md`](ADDING-A-MODEL.md)).
- **Make it cheaper.** Any idea that lowers the multiple; the table above says where each stage stands.
- **Prove on other hardware.** Another NVIDIA card, several GPUs, or a GPU that is not NVIDIA's.
- **Check a number.** Rerun a figure; if it does not match its record, say so.

[`CONTRIBUTING.md`](CONTRIBUTING.md) says how a change gets in.

## Read more

| To find | Read |
|---|---|
| An introduction, with demos | [the blog](https://darshankabariya.github.io/zkvm-inference/blog/) |
| Every measured table, run by run | [`RESULTS.md`](RESULTS.md) |
| How an operator would use it; what is and is not proved | [`INTEGRATION.md`](INTEGRATION.md) |
| Set-up, tests, how to reproduce each number | [`BUILDING.md`](BUILDING.md) |
| How to add a model | [`ADDING-A-MODEL.md`](ADDING-A-MODEL.md) |
| The research: question, baseline, designs, prior art, open questions | [`docs/README.md`](docs/README.md), [`docs/FAQ.md`](docs/FAQ.md) |
| How build B is built | [`docs/07-stage4-build-b.md`](docs/07-stage4-build-b.md) |
| What a proof states; the check; the two integer models (all drafts) | [`specs/`](specs/) |
| The code | [`crates/README.md`](crates/README.md) |
| The plan, the decisions, what was done day by day | [`plan/ROADMAP.md`](plan/ROADMAP.md), [`plan/DECISIONS.md`](plan/DECISIONS.md), [`research/log.md`](research/log.md) |

## How numbers are graded, and how to report an error

- **measured**: a run with a public method, by a named party, or a count read from source code or compiler
  output at a named commit.
- **derived**: computed here from cited inputs; the arithmetic is in `model/`.
- **projected**: an estimate of something that does not exist yet.
- **asserted**: a project reporting on its own system, including self-reported leaderboard entries.

A derived number is never presented as measured. `python3 -I model/public.py --check` derives the figures of this
page about the two models and build B from the records and requires each to stand here as printed. If a number is
wrong, or does not match its record, please open an issue with the file, the number and what you got instead:
[`CONTRIBUTING.md`](CONTRIBUTING.md).

## The models and their terms

- **GPT-2 124M** was released by OpenAI under its
  [Modified MIT License](https://github.com/openai/gpt-2/blob/9b63575ef42771a015060c964af2c3da4cf7c8ab/LICENSE).
- **Gemma 3 270M** is Google's model, released under the [Gemma Terms of Use](https://ai.google.dev/gemma/terms)
  and the [Gemma Prohibited Use Policy](https://ai.google.dev/gemma/prohibited_use_policy).
  `scripts/m10-setup.sh` downloads it, and whoever runs that script is bound by those terms.
- **Llama 3.2 1B** and **Llama 3.1 8B** are Meta's models, released under Meta's Llama 3.2 and Llama 3.1 Community
  License Agreements, each with Meta's acceptable use policy. `scripts/m30-setup.sh` downloads them from Meta's
  repositories, and whoever runs that script is bound by those terms.

No weights, tokenizer or integer weights file of any of these models is in this repository. Naming a model here says
which model a proof is about, and suggests no endorsement by its maker.

## Credit and licence

This work rests on public material from many projects: the inference-proofs benchmark, the zkVM teams, the
Ethereum Foundation's zkEVM benchmark runs, ethproofs, the stele and tessera design documents, OpenAI's GPT-2,
Google's Gemma 3 and Meta's Llama 3 as hosted on Hugging Face, and the published work on integer-only inference. The
full list, with links and dates: [`docs/06-sources.md`](docs/06-sources.md). This project is independent and is not
affiliated with or endorsed by any project, company or system it names, among them Succinct Labs (SP1), OpenAI,
Google, Meta, NVIDIA, FlashProve, SASH, DeepProve, tessera and the inference-proofs benchmark ([`NOTICE`](NOTICE)).

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or [MIT license](LICENSE-MIT), at your
option. The models keep their own terms.
