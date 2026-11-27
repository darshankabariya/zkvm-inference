# zkvm-inference v0.1.0

Research code: two models proved end to end; no security claim.

This release marks the state of the repository when it was made public, and carries two proof files as
assets. A proof verifies only against the guest program that made it, and later work will change both
programs; the tag keeps "these proofs verify with this code" true.

## The two proofs

Each is one compressed SP1 proof of the full request of the yardstick, 512 prompt tokens and the model's
greedy reply of 512 tokens, made once on one rented NVIDIA L40S with SP1 6.10.0's CUDA prover.

| File | Model | Bytes | SHA-256 | Proving | Record |
|---|---|---|---|---|---|
| `gpt2-124m-512x512.proof` | GPT-2 124M | 1,276,755 | `bbc4fb706bdd59bcca8702a4d243aa4f111bc6786826526e4087581e1fac9b35` | 2,484.701 s | `research/runs/M9-exit-test.md` |
| `gemma3-270m-512x512.proof` | Gemma 3 270M | 1,276,757 | `47e5e4e01c070e2e2271a72d464a335289c452d81c0957b0caaa5b75e52d54c8` | 5,254.337 s | `research/runs/M10-exit-test.md` |

Times and sizes are measured, one proof each. The two were made on different machines by different programs:
they are not a comparison of one thing changed.

## Verify them

You need Rust, Python 3 and curl. No GPU, no weights, no SP1 toolchain.

```sh
git clone https://github.com/darshankabariya/zkvm-inference.git
cd zkvm-inference
git checkout v0.1.0
scripts/verify-release.sh
```

The script downloads the two files, holds each to `release/v0.1.0/SHA256SUMS`, builds the two verifiers, and
verifies each proof against the request and the model commitment that the repository records
(`tests/requests/gpt2-512x512.txt`, `tests/requests/gemma3-512x512.txt`). Then it changes one thing at a time
in ten copies of each proof and request and requires the verifier to refuse each. Its last line is
`BOTH PROOFS VERIFIED, 10 CHANGED CASES REFUSED FOR EACH`. In a fresh clone on an Apple M4 Pro laptop that took
42.50 s, of which 0.55 s and 0.38 s verified the two proofs (measured, one run;
`research/runs/M11-exit-test.md`).

`VERIFIED` means that SP1's verifier accepts the proof for the recorded guest program and that the public values
are the claim: this model commitment, this prompt, this reply. **No security claim is made.** The specification
of the check inside the guest is a draft that nobody else has reviewed, and the code is unaudited. A refusal
shows that one change was refused, and nothing about changes that were not tried.

## What a proof file holds

The proof, and its public values: the mode, the model commitment (the SHA-256 of the integer weights file),
the semantics identifier, the token ids of the prompt and of the reply, and a digest of the logits that the
tests use. It holds no weight of a model, no hint and no tokenizer.

## The models, and a notice for Gemma

**GPT-2 124M** was released by OpenAI under its Modified MIT License
(https://github.com/openai/gpt-2/blob/9b63575ef42771a015060c964af2c3da4cf7c8ab/LICENSE). The first proof is of
a run of an integer version of it.

**Gemma 3 270M** is Google's model. The second proof is of a run of an integer version of it. The asset
`NOTICE-gemma.txt` (`release/v0.1.0/NOTICE-gemma.txt` in the repository) goes with that proof, and says:

> Gemma is provided under and subject to the Gemma Terms of Use found at gemma.ai/resources/terms

The terms are at https://ai.google.dev/gemma/terms, and use of Gemma is subject to the restrictions of their
section 3.2 and of the Gemma Prohibited Use Policy, https://ai.google.dev/gemma/prohibited_use_policy.

What this does and does not do. Section 3.1 of the terms sets four conditions for distributing Gemma or a
"Model Derivative": the use restrictions passed on as a binding provision, with notice of them; a copy of the
terms; a prominent notice on modified files; and the "Notice" file. Whether a proof of a run is a Model
Derivative is not established (`research/evidence/gemma3-findings.md`, section G6): a proof holds no weight.
This release carries the fourth, the notice, and points to the terms and to the use restrictions. It does not
carry a copy of the terms, a notice of modification or the restrictions as a provision of its own licence: so it
does not claim to meet section 3.1 for a Model Derivative. Nothing else of Gemma is published here: no weights,
no integer weights file, no hints, no tokenizer. This is a reading of the terms, not legal advice.

Naming a model here says which model was run. It suggests no endorsement by its maker.

## Licence

The code is licensed under either of the Apache License, Version 2.0 or the MIT license, at your option
(`LICENSE-APACHE`, `LICENSE-MIT`). The models keep their own terms.
