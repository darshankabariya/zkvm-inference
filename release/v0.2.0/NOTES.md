# zkvm-inference v0.2.0 (draft)

**Draft, 13 Dec 2026, updated 14 Dec 2026. Not released.** Whether to release, the version number and the date are the maintainer's
(`release/README.md`, "Build B's release").

Research code: build B, the second design, proved GPT-2 124M's full request end to end on one GPU; no security
claim.

This release would mark a state of the repository at which build B's guest program of 13 Dec 2026 is recorded
(milestone M33), and carry one proof file of that program as an asset (milestone M34). A proof verifies only against
the guest program that made it; the tag keeps "this proof verifies with this code" true after the program changes
again.

Pull-request numbers #1 to #32 in the commit messages and in the entries of `research/log.md` dated 7 to 10 Dec 2026
refer to the private development copy where this work was done, not to this repository.

## Which program (13 Dec 2026)

Until 13 Dec 2026 this draft named the program recorded on 9 Dec 2026, at commit `a7ec9be`, and M27's proof of it.
On 13 Dec 2026 milestone M33 changed the whole request's guest program: every challenge of its tensor proof is drawn
from three words of the transcript a coordinate, and a proof of work of 16 bits stands before the lookups' challenges
and before each opening's queries (`research/runs/M33-fix.md`, `research/runs/M33-general.md`), the changes that
section 7 of `research/soundness-terms-build-b.md` names. The same day milestone M34 proved the new program on one
H200 (`research/runs/M34-h200.md`); this draft now names that proof. M27's proof is not an asset of this release: it
verifies at commit `a7ec9be`, with that commit's `scripts/verify-release-b.sh`. The tag is the maintainer's. No
security claim either way.

## The proof

One compressed SP1 proof, made with SP1 6.10.0's CUDA prover, SP1 as released, on one rented NVIDIA H200 on 13 Dec
2026 (milestone M34, `research/runs/M34-h200.md`). It is a proof of a run of build B's guest program, which read a
tensor proof of GPT-2 124M's full request and verified it: 512 prompt tokens and the model's greedy reply of 512
tokens, `tests/requests/gpt2-512x512.txt`, the request of the first design's proof of GPT-2 124M in `v0.1.0`.

| File | Bytes | SHA-256 |
|---|---|---|
| `gpt2-124m-512x512-build-b.proof` | 1,276,795 | `492416aac42ec150309a2ee47306c2c95707afb6c44735305910e4758b3ca4c0` |

The program it is a proof of is tracked: `programs/tensor-model-guest`, 1,609,104 bytes, SHA-256
`cfcd7e44bc340490cee9daffe626df9312637825541123dbccf5200355706052`, verifying key hash
`0x0010a84d68c8c0610a48cdcc2e4c2a20bf4a1e4bfde1d0303bca4450fbeef3d3`
(`crates/tensor-model-verifier/program.txt`).

How long it took, on that machine, one request proved alone (measured, one proof; `research/runs/M34-h200.md`):

| Step | Time |
|---|---|
| The tensor proof: its witness and the proof | 39.508 s |
| SP1's compressed proof of the guest's run: the file of this release | 27.048 s |
| In all | 66.556 s |
| GPT-2 124M serving a reply of 512 tokens on the same machine, in 32-bit floats | 0.013596 GPU-seconds |

That is 4,895 times the serving time measured on the same machine, and 4,821 times the serving time that the
inference-proofs benchmark gives for an H200, 0.013806 GPU-seconds, of its run of 9 Dec 2026 in 32-bit floats (both
derived by `model/m34_h200.py`; the benchmark's figure is asserted: this project did not reproduce it). The serving
was the benchmark's way: vLLM 0.32.0 from its image, the engine's defaults and its four options, and its ladder of
concurrency, b at the lowest rung within 0.95 of the highest rate. The ladder's top rung, 2,048 requests at once, did
not run, because vLLM's server takes at most 1,024 prompts in one request, so the serving time is the benchmark's rule
applied to the rungs 1 to 1,024; and one switch was added for the machine's driver. A serving time measured on a
rented machine differs from one machine to the next; this machine's is 0.985 times the benchmark's. What was served
is the float GPT-2 124M in 32-bit floats; what was proved is the integer GPT-2 124M of `SPEC-0003`, with the same
architecture and size. The two proofs of `v0.1.0` are not assets of this release; they verify at the tag `v0.1.0`.

## Verify it

You need Rust, Python 3 and curl. No GPU, no weights, no SP1 toolchain, no protoc.

```sh
git clone https://github.com/darshankabariya/zkvm-inference.git
cd zkvm-inference
git checkout v0.2.0
scripts/verify-release-b.sh
```

The script downloads the file, holds it to `release/v0.2.0/SHA256SUMS`, builds the verifier
(`crates/tensor-model-verifier`, which depends on SP1's `sp1-verifier` and not on SP1's SDK), and verifies the proof
against the tracked request, the root `R` of the weights that the repository records and GPT-2 124M's description
(`descriptions/gpt2-124m.txt`). Then it changes one thing at a time in nine copies of the proof, of the request, of `R`
and of the description expected, and requires the verifier to refuse each for its reason. Its last line is `BUILD B'S
PROOF VERIFIED, 9 CHANGED CASES REFUSED`. On the development laptop, an Apple M4 Pro, the verifier took 0.03 s of wall
clock on the proof in each of three runs (measured; `research/runs/M34-h200.md`).

`VERIFIED` means that SP1's verifier accepts the proof for the recorded guest program and that the public values are
the claim, then 32 bytes, then the SHA-256 of GPT-2 124M's description (below). **No security claim is made:** build B
states one conjectured bound (D-026), on a heuristic basis and with no written argument for its protocol as composed.
For this program and one proof of one request of 512 + 512 tokens, a classical prover that makes at most Q calls to
the hash functions is accepted while the statement's relations or lookups do not hold for the claim, `R` and `C` with
probability at most Q x 2^-100.25 + Q^2 x 2^-247.9 + e_SP1, where e_SP1 is SP1's part as SP1 6.10.0's code states it
(`SECURITY.md`, "What a proof of build B rests on", gives the basis and what it assumes;
`research/soundness-bound-build-b.md`). Build B's checks inside the guest are this repository's own design
(`docs/07-stage4-build-b.md`), and nobody outside the project has audited them or the code; the project's own review
of the verifier is `research/review-2026-12-09-verifier.md`. A refusal shows that one change was refused, and nothing
about changes that were not tried: the nine cases of the script, and the 53 tamper cases of milestone M33, which were
tried on a request of 16 + 16 tokens at a piece of 2^22 and not on this proof (`research/runs/M33-general.md`).

## What the proof file holds

The proof, and its public values, 4,226 bytes, in this order (`SPEC-0001`, section 10):

- **the claim**, 4,162 bytes: the version of the claim's encoding (3), the mode (2, build B), `R`, the semantics
  identifier `intgpt2-v1`, the number of requests (one), and the token ids of the prompt and of the reply;
- **`C`**, 32 bytes: the root of the tensor proof's commitment to this request. The tensor proof is not published,
  so nothing is required of `C`; the verifier prints it;
- **the SHA-256 of the model's description**, 32 bytes: GPT-2 124M's, `descriptions/gpt2-124m.txt`,
  `0f71adab7929bf10a3f51a5effdf0f4f54e27629003f5946b3007a0203a0e426`. The description states the model's sizes and
  its wiring; the guest reads it and commits its SHA-256.

It holds no weight, no tensor proof, no hint and no tokenizer.

**`R`, not the SHA-256 of the weights.** Build B's claim names the model by `R`, the root of a commitment to the
integer weights file, `96361072cd714a5d92d06515d21a634db86b13127fc73b3372464f015e687777`. Whoever has the file
computes `R` and its SHA-256 (`9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a`, the commitment of
the first design and of the request file) with `tensor model-root` (`crates/tensor-host`); that the two are of one
file is checked there, outside the proof. Whoever has no file relies on the repository's record of both
(`research/runs/M27-h200.md`; the root has not changed since).

**The description is the reader's to compare.** The guest takes the description as an input and commits its SHA-256
as it read it; nothing in the proof ties it to `R` (`SPEC-0001`, section 10; `research/review-2026-12-09-verifier.md`,
finding F1). A proof whose description is not GPT-2 124M's is a proof of another computation over the same weights.
The verifier of this release refuses it (`REFUSED description`); whoever reads the public values another way must
compare them too.

## The model

**GPT-2 124M** was released by OpenAI under its Modified MIT License
(https://github.com/openai/gpt-2/blob/9b63575ef42771a015060c964af2c3da4cf7c8ab/LICENSE). The proof is of a run that
verified a proof of a run of an integer version of it. Naming the model here says which model was run. It suggests
no endorsement by its maker.

## Licence

The code is licensed under either of the Apache License, Version 2.0 or the MIT license, at your option
(`LICENSE-APACHE`, `LICENSE-MIT`). The model keeps its own terms.

## A later release

A change to build B's guest, or to the crates it is built from (`crates/tensor/model`, `crates/tensor/full`,
`crates/tensor/verify`), changes its key, and this proof is then refused by the verifier of `main`
(`REFUSED program`). It still verifies at its tag. A release after such a change needs a new proof, which needs a
GPU: a stated cost in GPU-hours and a decision first.
