# Integrating: what an operator would run

For someone who serves a model and wants to hand out proofs of its replies. The short answer: the prover, the
verifier and the scripts for one GPU machine exist and were run; a service around them does not. Proving one
reply of 512 + 512 tokens took 0.69 GPU-hours for GPT-2 124M and 1.21 GPU-hours for Gemma 3 270M, about 10^5
times the GPU time of serving it (derived, the newest proof of each: "What it cost here"). **No security claim is made**: the specifications
are drafts that nobody else has reviewed, and the code is unaudited.

The overview is [`README.md`](README.md); set-up and tests are in [`BUILDING.md`](BUILDING.md); the commands in
full, and why the guest stops when it stops, in [`crates/README.md`](crates/README.md).

## What a proof says, and what it does not

A verified proof says: **the integer model whose weights file has this SHA-256, run on this prompt, gives this
reply under greedy decoding**, each reply token being the top token of the logits before it
([`specs/SPEC-0001-claim.md`](specs/SPEC-0001-claim.md), a draft).

| It says | It does not say |
|---|---|
| which weights file, by its SHA-256, the model commitment | which model that file is. The verifier compares the commitment with one that you published; a proof about another file verifies as a proof about another file |
| the prompt and the reply, token by token | that the float model you serve would give the same reply. The integer model picks the float model's top token at 98.13 % (GPT-2 124M) and 95.85 % (Gemma 3 270M) of the positions of 20 short prompts (counts measured, percentages derived), not at all of them |
| that the reply is the greedy one | anything about sampling with a temperature, which is not built |
| that SP1's verifier accepts it for the recorded guest program | that the check inside that program is sound. Its specification is a draft with a sketch of an argument ([`specs/SPEC-0002-checked-matmul.md`](specs/SPEC-0002-checked-matmul.md), section 9) |
| | anything hidden: there is no zero knowledge. The verifier never sees the weights, but the proof was not built to hide them |

## The pieces, and which exist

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

| Piece | State |
|---|---|
| The converter from published weights to an integer weights file, for two models | built |
| The witness: the native run that writes the hints | built |
| The command that proves, with SP1's CPU or CUDA prover | built; run on one NVIDIA L40S |
| The verifier, which needs no weights, no hints, no GPU and no SP1 toolchain | built |
| Scripts that pack the code and data, set a GPU machine up and run a proof | built; they rent nothing and contact no provider |
| A queue, delivery of proofs, retries | not built |
| Several requests in one proof | built: a batch of 1 to 256 requests on one model in one proof; eight requests of 16 + 16 tokens proved on one NVIDIA L40S for each model (`research/runs/M12-exit-test.md`) |
| Serving the integer model on GPUs at speed | not built: the serving times here are of the float model |
| Sampling with a temperature | not built: greedy replies only |
| Zero knowledge | not built ([`plan/DECISIONS.md`](plan/DECISIONS.md), P-6, open) |

## Once per model: the weights file and its commitment

The set-up scripts download a model and convert it (what they install and download is in `BUILDING.md`):

```
scripts/m1-setup.sh        # GPT-2 124M   -> out/gpt2-int.bin,   128,057,104 bytes
scripts/m10-setup.sh       # Gemma 3 270M -> out/gemma3-int.bin, 273,120,524 bytes; read "The models' terms" below first
cargo build --release
target/release/intgpt2 commit --weights out/gpt2-int.bin      # prints the model commitment
```

The commitment is the SHA-256 of the integer weights file, so anyone who holds the file can check it with
`shasum -a 256`. Publish it once; the weights need not be published. Two things to know:

- The converter uses floating point. Another machine may write a file that differs in a few integers, and so
  has another commitment (`specs/SPEC-0003-integer-gpt2.md`, section 8). Convert once and copy that file to every
  prover machine.
- The commitments in this repository's records are those of the files made on its development machine:
  `9143b1e2...500a` for GPT-2 124M and `917470a3...43df` for Gemma 3 270M, in full in
  `tests/expected/gpt2-int.digests.txt` and `tests/expected/gemma3-int.digests.txt`.

## Per request: witness, prove

The inputs are the prompt and the reply as token ids, in a request file with the commitment and the semantics
identifier (`tests/requests/` has examples). The reply must be the integer model's own greedy reply: with any
other reply the guest stops and there is no proof.

```
# a request: the first P tokens of a tokenised text as the prompt, and the model's greedy reply of R tokens
target/release/intgpt2 make-request --weights out/gpt2-int.bin --tokens tests/prompts/prompts.tokens.txt --id p01 --prompt 16 --new 16 > request.txt
# the hints: every matrix product of the forward pass, computed natively
target/release/intgpt2 witness --weights out/gpt2-int.bin --request request.txt --out hints.bin
# the proof: on a GPU machine, with crates/sp1 built with the feature cuda
crates/sp1/target/release/intgpt2-sp1 prove --prover cuda --weights out/gpt2-int.bin --request request.txt --hints hints.bin --proof reply.proof
```

The commands choose the architecture by the weights file. `prove` first runs the check natively and refuses to
start if the guest it was built with is not the recorded program. The weights and the hints never leave the
prover's machine; the proof and the request are what a verifier gets.

**Several requests in one proof.** `witness`, `prove` and the verifier take `--request` once or several times.
Given several, they make, prove and verify one batch: the requests in the order given, on one model, in one
proof. The hints of the batch go into one file.

```
target/release/intgpt2 witness --weights out/gpt2-int.bin --request a.txt --request b.txt --out hints.bin
crates/sp1/target/release/intgpt2-sp1 prove --prover cuda --weights out/gpt2-int.bin --request a.txt --request b.txt --hints hints.bin --proof batch.proof
```

A proof pays some costs once however many requests it covers: the hash of the weights file and the check's one
pass over every weight matrix. Proved on one NVIDIA L40S, a batch of eight requests of 16 + 16 tokens took
879.427 s for GPT-2 124M, 109.928 s per request, 4.88 times cheaper per request than one such request proved
alone on the same machine, and 1,974.469 s for Gemma 3 270M, 246.809 s per request, 4.71 times cheaper per
request (times measured, one proof each, all four with the patched GPU server described below; the rest
derived: `python3 -I model/m12_stage2.py --proofs`). In SP1's executor the same batch costs 5.13 times less
prover gas per request for GPT-2 124M and 5.11 times less for Gemma 3 270M, and two full requests in one proof
1.11 times less each for GPT-2 124M and 1.12 times less for Gemma 3 270M (derived from measured runs:
`python3 -I model/m12_stage2.py`; figures of the executor, not proving times: no batch of full requests was
proved). So a batch pays for short requests and hardly for long ones. What a batch states and does not state
is in `specs/SPEC-0001-claim.md`, section 9: each request's reply is the model's greedy reply to its prompt,
in the order listed, and nothing about requests that are not in it. **Whoever verifies one request of a batch
needs every request of it**: the proof's public values hold all prompts and replies, and the verifier takes one
request file for each. A batch across users would show each user's prompt and reply to the others; nothing
here commits to a request by a hash instead.

`crates/sp1` is built with the CUDA prover on x86-64 Linux by
`(cd crates/sp1 && cargo build --release --locked --features cuda)`, with the SP1 toolchain and `protoc` of
`BUILDING.md`, "Set up"; SP1's GPU server and NVIDIA's runtime library must be there too, which
`scripts/m5-gpu-setup.sh` fetches and checks. That script is the way this was done here, and the only one tried.

For a rented or remote GPU machine there are three scripts, described in `BUILDING.md`, "Set up, M5":
`scripts/m5-bundle.sh` packs the code, the weights file and the requests here; `scripts/m5-gpu-setup.sh`
installs what is needed there and refuses a card or a driver it cannot use; `scripts/m5-gpu-run.sh` makes the
proof in the background, samples the GPU and the CPUs, and verifies the proof on the machine. Add
`--model gemma3` for the second model. The fastest recorded configuration gave the proving command three of
SP1's own settings:

```
scripts/m5-gpu-run.sh 512x512 --env SP1_WORKER_VERIFY_INTERMEDIATES=false --env SP1_WORKER_USE_FIXED_PK=true --env SP1_WORKER_NUM_CORE_WORKERS=8
```

The first of the three turns off SP1's own check of each shard proof inside the prover; the final proof is
still verified. What each setting does, read in SP1's source: `research/evidence/sp1-findings.md`, section H15.

## Verify

```
crates/verifier/target/release/intgpt2-verify --proof reply.proof --request request.txt --commitment <the published commitment>
crates/verifier-gemma3/target/release/intgpt2-verify --proof reply.proof --request request.txt --commitment <...> --semantics intgemma3-v1
```

Build either with `cargo build --release --locked --manifest-path crates/verifier/Cargo.toml` (or
`crates/verifier-gemma3/Cargo.toml`); it needs Rust and nothing of SP1's toolchain. Each model has its own
build of the same verifier code, because a verifier accepts proofs of one guest program. The last line is
`VERIFIED`, or `REFUSED` with a word and the reason: another program, another model commitment, another prompt
or reply, a changed proof, a run that did not end with exit code 0 (the table of words is in
`crates/README.md`, "The verifier"). Pass the commitment that you trust; it is not taken from the request file.

For a proof of a batch, give the verifier every request file, in the order of the batch:
`--request a.txt --request b.txt`. It prints one line `accepted:` for each request. It refuses another number of
requests (`claim-requests`) and a request that is not the expected one at its place, which covers two requests
exchanged, one repeated, one left out and one token changed.

Two real proofs to try it on are published with the release `v0.1.0`: `scripts/verify-release.sh`
(`README.md`, "Check a real proof yourself").

## What it cost here

One proof of each column, the newest of each model, both made once on the same rented machine with one NVIDIA
L40S on 28 Nov 2026, with the three settings above. The models and the programs differ: the columns are not a
comparison of one thing changed.

| The full request, 512 + 512 tokens | GPT-2 124M | Gemma 3 270M | Grade |
|---|---|---|---|
| Proving | 2,466.357 s, 0.69 GPU-hours | 4,340.115 s, 1.21 GPU-hours | time measured; GPU-hours derived |
| Proving over serving one reply at full load, on the same machine | 9.32 x 10^4 | 1.11 x 10^5 | derived |
| The proof | 1,276,763 bytes | 1,276,765 bytes | measured |
| Verifying it on a laptop | 0.36 s | 0.36 s | measured, one run each, the first of a newly built verifier |
| Building that verifier on the laptop, the Rust crates already downloaded | 19.86 s | 17.23 s | measured, one run |
| Integer weights file | 128,057,104 bytes | 273,120,524 bytes | measured |
| Hints | 782,698,496 bytes | 1,273,118,720 bytes | derived from the specifications |
| GPU memory in use, at most | 27,347 MiB | 27,347 MiB | measured, sampled every 5 s |
| Peak resident memory of SP1's GPU server | 32,781,357,056 bytes | 47,461,855,232 bytes | measured |
| CPUs the machine's container allowed | 40.96 | 40.96 | measured |
| SHA-256 of the proof | `9b636aebcd9208aa7aec76850eccae609689b89a5ed6b8aad7bf29b92b2e7e85` | `e4ef2bc879fbcaf3aca70e2c137fe5aa87ae9e0d83d37d842488f2160ee3c1c5` | measured |

- **These two proofs were made with SP1 as released**, its GPU server included, the one that
  `scripts/m5-gpu-setup.sh` fetches. The same programs were also proved on a slower machine with a patched
  build of that server, the process that drives the card: 3,185.269 s and 5,627.036 s, 9.93 x 10^4 and
  1.27 x 10^5 times that machine's serving (measured; multiples derived). The patched build is SP1's source at
  tag `v6.10.0` with `patches/sp1-gpu-server-v6.10.0-permit.patch`, built by `scripts/m12-gpu-server-build.sh`
  on the machine. It is not SP1's code and Succinct Labs has not reviewed it; the zkVM, its proof system and
  its verifier are SP1's own. Against the released server it showed no gain on the short request (0.996 times
  the time over both models, derived from four proofs on one machine), so an operator has no reason to build
  it.
- **Earlier proofs, on other machines, by the programs before**: 2,484.701 s for GPT-2 124M (8.02 x 10^4 times
  serving) on a machine whose container allowed 40.96 CPUs, and 5,254.337 s for Gemma 3 270M (1.20 x 10^5)
  on one that allowed 30.60 (measured; multiples derived; `RESULTS.md`). The machine of the table proved
  those earlier programs in 0.992 and 0.921 times the time of their machines, on a short request, and the
  slower machine in 1.328 and 1.191 times (derived, one proof on each): the machine matters as much as the
  last changes to the programs. Gemma 3 270M's proof of the table is faster than its earlier one by more than
  the machine explains; GPT-2 124M's is not, and its multiple is higher than the earlier one because the
  machine of the table serves faster too: the earlier 8.02 x 10^4 was derived with a serving run made on
  another machine than its proof, and `README.md` leads with it as the model's lowest multiple.
- The proving time is SP1's prover alone. Making the reply and the hints (seconds, natively) and setting up the
  key (about 11 s for each model in these runs) are not in it.
- GPU-hours are of one L40S. No price is given: this repository records none
  ([`plan/DECISIONS.md`](plan/DECISIONS.md), D-014).
- The CPUs matter. With SP1's defaults the GPU was idle while its server's one permit was free, that is while
  the prover's workers were busy on the CPUs; with eight core workers the permit was held almost all the time
  (`RESULTS.md`, the paragraph that begins "Milestone M9").
- The record: `research/runs/M12-full-requests.md`, with both serving runs in its sections 13 and 14; the
  proofs on the slower machine: `research/runs/M12-exit-test.md`; the earlier proofs:
  `research/runs/M9-exit-test.md` and `research/runs/M10-exit-test.md`. The figures:
  `python3 -I model/public.py`, `python3 -I model/m12_stage2.py --proofs` (with
  `research/runs/M12-full-requests.md` for the table's machine), `python3 -I model/m5_proof.py --m9`,
  `python3 -I model/m10_gemma3.py`.

## What one could do with it today

At about 10^5 times the cost of serving, proving every reply is not realistic. Two patterns are: prove a sample
of replies chosen after they were served, or prove a reply only when someone disputes it. **Neither is built or
measured here, and neither is a security claim.**

A real service would still need:

- sampling with a temperature (only greedy replies are proved);
- a decision on which requests go into one proof: batches are built (above), a policy for forming them is not;
- larger models (only GPT-2 124M and Gemma 3 270M were run; Llama 3.1 8B is projected in `docs/02-designs.md`);
- zero knowledge, if the weights must stay hidden from whoever holds the proof;
- a reviewed soundness argument for the check;
- the integer model served at speed, or a statement of how far the served model may differ from it.

## The models' terms

This is a reading of texts, not legal advice.

- **GPT-2 124M** was released by OpenAI under its Modified MIT License
  (https://github.com/openai/gpt-2/blob/9b63575ef42771a015060c964af2c3da4cf7c8ab/LICENSE).
- **Gemma 3 270M** is Google's model, released under the Gemma Terms of Use (https://ai.google.dev/gemma/terms)
  with the Gemma Prohibited Use Policy (https://ai.google.dev/gemma/prohibited_use_policy).
  `scripts/m10-setup.sh` downloads it, and whoever runs that script is bound by both. The integer weights file
  is a modification of the model's weights. This repository distributes neither. If you distribute that file,
  or offer the model as a service, the conditions of section 3.1 of the terms apply to you: the use
  restrictions passed on with notice, a copy of the terms, a notice that the files were modified, and the
  "Notice" file. What the terms say, with short quotations: `research/evidence/gemma3-findings.md`, section G6.

Naming a model here says which model was run; it suggests no endorsement by its maker.
