# zkvm-inference v0.2.0 (draft)

**Draft, 9 Dec 2026. Not released.** Whether to release, the version number and the date are the maintainer's
(`release/README.md`, "Build B's release").

Research code: build B, the second design, proved GPT-2 124M's full request end to end on one GPU; no security
claim.

This release would mark the state of the repository at which build B's guest program was recorded, commit
`a7ec9be`, and carry one proof file as an asset. A proof verifies only against the guest program that made it, and
later work changed that program on 11 Dec 2026 (one program for every model, which reads the model's description in
place of its nine sizes); the tag keeps "this proof verifies with this code" true.

Pull-request numbers #1 to #32 in the commit messages and in the entries of `research/log.md` dated 7 to 10 Dec 2026
refer to the private development copy where this work was done, not to this repository.

## Which program to tag: M27's or M33's (13 Dec 2026)

This draft names M27's program, at commit `a7ec9be`, and carries M27's proof. On 13 Dec 2026 milestone M33 changed the
whole request's guest program: every challenge of its tensor proof is drawn from three words of the transcript a
coordinate, and a proof of work of 16 bits stands before the lookups' challenges and before each opening's queries
(`research/runs/M33-fix.md`, `research/runs/M33-general.md`). It made the changes that section 7 of
`research/soundness-terms-build-b.md` names, after that note listed the tensor proof's error terms as M30's program
runs it, on formulas that are conjectured for this protocol; M27's program draws its challenges as M30's does.
**Recommended: tag the program of M33, not M27's.** That needs a proof of M33's program first, made on a GPU, with a
stated cost in GPU-hours and the maintainer's decision; this file's proof, its SHA-256, the program and the commit
named here would then change. The tag is the maintainer's. No security claim either way.

## The proof

One compressed SP1 proof, made with SP1 6.10.0's CUDA prover, SP1 as released, on one rented NVIDIA H200 on 9 Dec
2026 (milestone M27, `research/runs/M27-h200.md`). It is a proof of a run of build B's guest program, which read a
tensor proof of GPT-2 124M's full request and verified it: 512 prompt tokens and the model's greedy reply of 512
tokens, `tests/requests/gpt2-512x512.txt`, the request of the first design's proof of GPT-2 124M in `v0.1.0`.

| File | Bytes | SHA-256 |
|---|---|---|
| `gpt2-124m-512x512-build-b.proof` | 1,276,835 | `09a367789c380aeebeaca5ee5357309960e1cec48f72c6b5493c7b3e690ab394` |

The program it is a proof of is tracked: `programs/tensor-model-guest`, 857,296 bytes, SHA-256
`aecc1086a667e3088b4ff5167c41d982f763d36e299352426662c3e70c391371`, verifying key hash
`0x000e8c89f9b29ef46ddac2e85668dff44158bdef5d6c76e3931bf43aa107d8a6`
(`crates/tensor-model-verifier/program.txt`).

How long it took, on that machine, one request proved alone (measured, one proof; `research/runs/M27-h200.md`):

| Step | Time |
|---|---|
| The tensor proof: its witness and the proof | 40.422 s |
| SP1's compressed proof of the guest's run: the file of this release | 26.011 s |
| In all | 66.433 s |
| GPT-2 124M serving the same reply on the same machine | 0.013791 GPU-seconds |

That is 4,817 times the serving time measured on the same machine, and 4,812 times the serving time that the
inference-proofs benchmark gives for an H200, 0.013806 GPU-seconds, of its run of 9 Dec 2026 in 32-bit floats (both
derived by `model/m27_card.py`; the benchmark's figure is asserted: this project did not reproduce it). Until that run
the benchmark gave 0.010218 GPU-seconds, of a run in bfloat16, and the multiple over it was 6,501 times. The serving
set-up was untuned and did not fill the card, and the serving time measured on a rented machine differs from one machine
to the next; this machine's, in bfloat16, is 0.999 times the benchmark's. What was served is the float GPT-2 124M in
bfloat16; what was proved is the integer GPT-2 124M of `SPEC-0003`, with the same architecture and size. The two proofs
of `v0.1.0` are not assets of this release; they verify at the tag `v0.1.0`.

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
against the tracked request and the root `R` of the weights that the repository records. Then it changes one thing
at a time in eight copies of the proof, of the request and of `R`, and requires the verifier to refuse each for its
reason. Its last line is `BUILD B'S PROOF VERIFIED, 8 CHANGED CASES REFUSED`. On the development laptop, an Apple
M4 Pro, the verifier took 0.36 s and 0.48 s on the proof in its first run after a build, and 0.03 s in the runs
after (measured; `research/log.md`, 9 Dec 2026).

`VERIFIED` means that SP1's verifier accepts the proof for the recorded guest program and that the public values are
the claim, then 32 bytes, then GPT-2 124M's nine sizes (below). **No security claim is made.** Build B's checks
inside the guest are this repository's own design (`docs/07-stage4-build-b.md`), and nobody outside the project has
audited them or the code; the project's own review of the verifier is `research/review-2026-12-09-verifier.md`. A refusal shows that one change was refused, and nothing about changes that were not tried: the eight cases of
the script, and the 47 tamper cases of milestone M24, which were tried on a request of 16 + 16 tokens at a piece of
2^22 and not on this proof (`research/runs/M24-guest.md`).

## What the proof file holds

The proof, and its public values, 4,266 bytes, in this order (`SPEC-0001`, section 10):

- **the claim**, 4,162 bytes: the version of the claim's encoding (3), the mode (2, build B), `R`, the semantics
  identifier `intgpt2-v1`, the number of requests (one), and the token ids of the prompt and of the reply;
- **`C`**, 32 bytes: the root of the tensor proof's commitment to this request. The tensor proof is not published,
  so nothing is required of `C`; the verifier prints it;
- **the nine sizes of the model**, eight bytes each: `n_layer` 12, `n_embd` 768, `n_head` 12, log2 of a head's size
  6, `d_mlp` 3,072, the vocabulary 50,257, `n_ctx` 1,024, the entries of the table `EXP` 22,528, log2 of those of
  `GELU` 14.

It holds no weight, no tensor proof, no hint and no tokenizer.

**`R`, not the SHA-256 of the weights.** Build B's claim names the model by `R`, the root of a commitment to the
integer weights file, `96361072cd714a5d92d06515d21a634db86b13127fc73b3372464f015e687777`. Whoever has the file
computes `R` and its SHA-256 (`9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a`, the commitment of
the first design and of the request file) with `tensor model-root` (`crates/tensor-host`); that the two are of one
file is checked there, outside the proof. Whoever has no file relies on the repository's record of both
(`research/runs/M27-h200.md`).

**The sizes are the reader's to compare.** The guest takes the nine sizes as an input and commits them as it read
them; nothing in the proof ties them to `R` (`research/review-2026-12-09-verifier.md`, finding F1). A proof whose
sizes are not GPT-2 124M's is a proof of another computation over the same weights. The verifier of this release
refuses it (`REFUSED sizes`); whoever reads the public values another way must compare them too.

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
