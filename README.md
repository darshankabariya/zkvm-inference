# zkvm-inference

zkvm-inference proves that a language model gave this reply to this prompt, and anyone can check the proof on a laptop
with no GPU. A user who calls a model through an API gets a reply and no evidence of which model gave it; a proof is
meant to be that evidence, for one reply, and its reader needs no weights. This project's prover commits to every
value of the model's forward pass and proves its tensor work on a GPU; a program inside
[SP1](https://github.com/succinctlabs/sp1) 6.10.0, a general-purpose zkVM used as released, verifies that tensor
proof; and SP1 proves the program's run, so a reader checks one SP1 proof of about 1.3 MB. A model is named by a
commitment to its weights and described by a short text file of its sizes and operations
([`descriptions/`](descriptions/README.md)), so one prover and one guest program serve every model a description
names: GPT-2 124M, Gemma 3 270M and Llama 3.2 1B so far, each as an integer version of the model. How it is built:
[`docs/07-stage4-build-b.md`](docs/07-stage4-build-b.md), where it is called build B.

**Research code: three models proved end to end, each on one GPU; no security claim.**

## What a proof states, and what it does not

A proof states that the integer model whose weights file has the root `R`, given this prompt, gives this greedy
reply, computed as the model's description says. Its public values are the claim, which names the model by `R` and
holds the prompt and the reply, then `C`, 32 bytes of the tensor proof, then the SHA-256 of the model's description
([`SPEC-0001`](specs/SPEC-0001-claim.md), section 10). `VERIFIED` means that SP1's verifier accepts the proof for the
recorded guest program and that the public values are the claim.

It does not show:

- **A level of security beyond a conjectured bound.** Build B's stated soundness level is this conjectured bound: its
  basis is heuristic, and no written argument yet covers its protocol as composed. The bound in its own words (D-026),
  what a proof rests on and what its reader still trusts are in
  [`SECURITY.md`](SECURITY.md#what-a-proof-of-build-b-rests-on). The code is
  not audited, and the specifications are drafts.
- **Which model the description is.** Nothing in the proof ties the description to `R`. The verifier compares its
  SHA-256 with that of the model it expects, and so must anyone who reads the public values another way.
- **That the served model gave the reply.** The integer model is proved; a provider serves the float model.
  Fidelity, below, is how often the two pick the same token.
- **Anything hidden.** The verifier never sees the weights, but the proof is not built to hide them.
- **Sampled replies.** Only greedy replies are proved, one request to a proof.

A refused tamper case shows that this change was refused, and nothing about changes that were not tried.

## Where it stands

| Model | Tokens (prompt + reply) | Proving time | Proved on | Proof size | Verify time (laptop, no GPU) | Cost vs serving | Fidelity | Record |
|---|---|---|---|---|---|---|---|---|
| GPT-2 124M (OpenAI) | 512 + 512 | **74.1 s** a reply, in a session of five | NVIDIA H200 | 1.28 MB | 0.03 s, the verify call alone | **5,364x**; 5,581x over serving on the same machine, in 32-bit floats | 98.13 % | [M35](research/runs/M35-h200.md) |
| Gemma 3 270M (Google) | 512 + 512 | **121.1 s** | NVIDIA H200 | 1.28 MB | 0.04 s, the verify call alone | **6,195x** over serving on the same machine, in bfloat16 | 95.85 % | [M32](research/runs/M32-h200.md) |
| Llama 3.2 1B (Meta) | 512 + 512 | **204.3 s** | NVIDIA H200 | 1.28 MB | 0.03 s, the verify call alone | **12,665x** over serving on the same machine, in bfloat16 | 96.88 % | [M32](research/runs/M32-h200.md) |
| Llama 3.1 8B (Meta) | 512 + 512 | **250.0 s** a reply, in a session of five | NVIDIA H200 | 1.28 MB | to be measured | **5,798x** over the benchmark's serving time | 98.02 % | [M43](research/runs/M43-h200.md) |

Times and sizes are measured, one session or one proof each; GPT-2 124M's and Llama 3.1 8B's time a reply, cost vs
serving and fidelity are derived.

- **Cost vs serving** is the multiple of the [inference-proofs benchmark](https://inferenceproofs.ai/checks): GPU time
  to prove one reply over GPU time to serve it. GPT-2 124M's is a reply of a session of five requests, proved one after
  another through the benchmark's harness and the adapter of a fork (milestone M35): the prove call less the writing
  of the five replies, over five, so it holds SP1's set-up and the loading once a session. Gemma 3 270M's and Llama 3.2
  1B's are of one request proved alone, and cover the witness, the tensor proof and SP1's proof, without SP1's set-up
  or the loading. GPT-2 124M's divides by the benchmark's serving time for an H200, 0.013806 GPU-seconds a reply, of
  its run of 9 Dec 2026 in 32-bit floats (asserted: not reproduced here); beside it, serving measured on the same
  machine the benchmark's way, 0.013269 GPU-seconds, whose top rung of concurrency, 2,048 requests at once, did not run
  (vLLM's server takes at most 1,024 prompts a request). Llama 3.1 8B's is a reply of a session of five requests on
  one H200 (milestone M43), the session less its set-up over five, over the benchmark's serving time for an H200,
  0.043112 GPU-seconds a reply (asserted); with the set-up divided in, 5,885x (derived, `model/m43_h200.py`).
  Gemma 3 270M's and Llama 3.2 1B's divide by serving measured on the machine of their proofs, another H200, in
  bfloat16: 0.019542 and 0.016132 GPU-seconds.
- **Serving was not tuned.** The GPU was 65.5 % in use on average over GPT-2 124M's ladder of milestone M34, and
  17.6 % and 49.2 % while Gemma 3 270M and Llama 3.2 1B were served (derived); a tuned set-up could serve faster, which
  would raise each multiple. No proving time holds the commitment of the weights, done once a model:
  from 19 s for GPT-2 124M to 105 s for Llama 3.2 1B on that H200. SP1's key, about 12 s, is in GPT-2 124M's time a
  reply, once a session, and in neither of the other two.
- **Which program.** GPT-2 124M's proofs (13 and 15 Dec 2026) are of the guest program that `main` recorded from 13
  to 18 Dec 2026: they verify at the tag `v0.2.0`. Since milestone M37 ([record](research/runs/M37-general.md))
  `main` records another, which lays the request's columns out block by block. Llama 3.1 8B's proofs (milestone M43,
  20 Dec 2026) and Llama 3.1 8B Instruct's (the rehearsal of milestone M44) are of it: they verify at the tag `v0.3.0`. Gemma 3
  270M's and Llama 3.2 1B's (12 Dec 2026) are of the program before the tag's, which drew its challenges another
  way: they verify at commit `61a87bc`.
- **Fidelity** is this repository's measure, not the benchmark's: how often the integer model picks the float model's
  top token, over the positions of 20 short prompts. On the benchmark's own fidelity check, as this repository reads
  it, GPT-2 124M's integer replies pass and are rated "Mostly met", not the top rating
  ([record](research/runs/fidelity-gate.md)).
- **Llama 3.1 8B Instruct**, the model of the inference-proofs benchmark's 8B rung, is Llama 3.1 8B's statement with
  other weights (milestone M44, [record](research/runs/M44-instruct-8b.md)). In the rehearsal of the benchmark's adapter
  on one rented H200, a session of five requests of it was proved and verified: 259.5 s a reply with the session's
  set-up held in, 6,020x (derived by the benchmark's formulas; one session, on a machine with fewer CPUs than the
  benchmark's). On the benchmark's own top-token check, its fifteen replies to the benchmark's prompts have the
  reference's top token at 97.32 % of their fresh positions, rated "Mostly met" as this repository reads the standard
  (derived). The benchmark's own runs decide the figures it states.
- **One run each.** Each figure is of one proof on one rented machine, so no spread is known, and the rows are not a
  comparison of the models.

Every proof, the first design's of the release `v0.1.0` included, is in [`RESULTS.md`](RESULTS.md) with its machine,
settings and record.

## Check a published proof

GPT-2 124M's proof of milestone M34 ([record](research/runs/M34-h200.md)), of the same program as M35's, is the asset
of the release `v0.2.0`. With Rust, Python 3 and curl, and no GPU, weights or SP1 toolchain:

```sh
git clone --branch v0.2.0 https://github.com/darshankabariya/zkvm-inference.git && cd zkvm-inference && scripts/verify-release-b.sh
# last line: BUILD B'S PROOF VERIFIED, 9 CHANGED CASES REFUSED
```

The script downloads the proof, 1,276,795 bytes, and holds it to its SHA-256,
`492416aac42ec150309a2ee47306c2c95707afb6c44735305910e4758b3ca4c0`. It builds the verifier and verifies the proof
against the tracked request, the root `R` of the weights that the repository records and GPT-2 124M's description,
then changes one thing at a time, nine times, and requires each copy to be refused for its reason. A proof verifies
only against the program that made it, so the command takes the tag `v0.2.0`: since milestone M37
([record](research/runs/M37-general.md)) `main` records another program, whose verifier refuses this proof as
another program's.

The first design's two proofs, of GPT-2 124M and Gemma 3 270M, are the assets of the release `v0.1.0`, and they
verify at its tag: `git checkout v0.1.0 && scripts/verify-release.sh`
([`BUILDING.md`](BUILDING.md#verify-the-published-proofs)).

## Build and test

Rust, Python 3, SP1's toolchain 6.10.0, protoc and uv ([`BUILDING.md`](BUILDING.md#set-up)); then, on a laptop:

```sh
scripts/m1-setup.sh --env-only     # the Python environment of convert/
scripts/test-all.sh --quick        # every test that needs no downloaded model and no proof
```

`scripts/m1-setup.sh` without the option also downloads GPT-2 124M and converts it, for the whole suite
(`scripts/test-all.sh`). [`BUILDING.md`](BUILDING.md) maps the repository, and says how each figure is reproduced
and how a request is proved on a rented GPU; [`INTEGRATION.md`](INTEGRATION.md) gives the commands, among them
`tensor card-session`, which proves a session of requests in one process.

## Roadmap

1. **Stage 1, the whole model as plain code in the zkVM:** done, kept as the baseline; its cost is projected, never proved.
2. **Stage 2, the first design, every matrix product checked inside the zkVM:** done for GPT-2 124M and Gemma 3 270M, the release `v0.1.0`.
3. **Stage 3, the tensor proof outside the zkVM, with SP1 checking it (build B):** done for the three models above; its proof of GPT-2 124M's full request is the asset of the release `v0.2.0` (15 Dec 2026).
4. **Stage 4, the next goal:** 1,000x for GPT-2 124M's full request; about 100 models through the general prover, Llama 3.1 8B first; one container image that runs every test (a proposal); larger models, across GPUs.
5. Each item's measurable "done", the reasons and what comes after: [`plan/ROADMAP.md`](plan/ROADMAP.md). The stages were numbered anew on 14 Dec 2026, when the precompile stage was dropped ([D-027](plan/DECISIONS.md)).

## Contribute

Questions, reviews, ideas and pull requests are welcome, and so is a note from anyone working on the same problem.
The way in is an [issue](https://github.com/darshankabariya/zkvm-inference/issues): nothing needs to be finished
first. Help counts most in reviewing build B's checks and its conjectured bound
([`research/soundness-bound-build-b.md`](research/soundness-bound-build-b.md)), adding a model through a description
([`ADDING-A-MODEL.md`](ADDING-A-MODEL.md)), making a proof cheaper, and rerunning a figure: if one does not match its
record, say so. [`CONTRIBUTING.md`](CONTRIBUTING.md) says how a change gets in.

More to read: every measured table in [`RESULTS.md`](RESULTS.md); what an operator would run in
[`INTEGRATION.md`](INTEGRATION.md); the research in [`docs/README.md`](docs/README.md); the decisions and the log in
[`plan/DECISIONS.md`](plan/DECISIONS.md) and [`research/log.md`](research/log.md); and an introduction with demos,
written for the first design, in [the blog](https://darshankabariya.github.io/zkvm-inference/blog/).

## How numbers are graded, and how to report an error

- **measured**: a run with a public method, by a named party, or a count read from source code or compiler
  output at a named commit.
- **derived**: computed here from cited inputs; the arithmetic is in `model/`.
- **projected**: an estimate of something that does not exist yet.
- **asserted**: a project reporting on its own system, including self-reported leaderboard entries.

A derived number is never presented as measured. `python3 -I model/public.py --check` derives the figures of this
page from the records and requires each to stand here as printed. If a number is wrong, or does not match its
record, please open an issue with the file, the number and what you got instead: [`CONTRIBUTING.md`](CONTRIBUTING.md).

## The models and their terms

- **GPT-2 124M** was released by OpenAI under its
  [Modified MIT License](https://github.com/openai/gpt-2/blob/9b63575ef42771a015060c964af2c3da4cf7c8ab/LICENSE).
- **Gemma 3 270M** is Google's model, released under the [Gemma Terms of Use](https://ai.google.dev/gemma/terms)
  and the [Gemma Prohibited Use Policy](https://ai.google.dev/gemma/prohibited_use_policy).
  `scripts/m10-setup.sh` downloads it, and whoever runs that script is bound by those terms.
- **Llama 3.2 1B**, **Llama 3.1 8B** and **Llama 3.1 8B Instruct** are Meta's models, released under Meta's Llama 3.2
  and Llama 3.1 Community License Agreements, each with Meta's acceptable use policy. `scripts/m30-setup.sh` downloads
  the first two from Meta's repositories and the Instruct model from the copy that the inference-proofs benchmark pins,
  each of its files held to the benchmark's size and SHA-256, and whoever runs that script is bound by those terms.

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
