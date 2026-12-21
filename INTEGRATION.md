# Integrating: what an operator would run

For someone who serves a model and wants to hand out proofs of its replies. The short answer: the prover, the
verifier and the scripts for one GPU machine exist and were run; a service around them does not. With build B, the
current design, GPT-2 124M's request of 512 + 512 tokens took 66.556 s on one NVIDIA H200: 4,821 times the benchmark's
serving time for that card, of its run of 9 Dec 2026 in 32-bit floats, which is asserted, and 4,895 times serving
measured on the same machine in 32-bit floats, the benchmark's way, untuned (derived: "Build B, the current design").
On another H200, Gemma 3 270M's took 121.051 s and Llama 3.2 1B's 204.320 s:
6,195 and 12,665 times serving measured on that machine in bfloat16, untuned (derived;
[`research/runs/M32-h200.md`](research/runs/M32-h200.md)). With the
first design, of the release `v0.1.0`, the same request took 0.69 GPU-hours for GPT-2 124M and 1.21 GPU-hours for
Gemma 3 270M, about 10^5 times the GPU time of serving it (derived, the newest proof of each: "What it cost here").
**No security claim is made**: the specifications are drafts that nobody else has reviewed, and the code is
unaudited. What a proof of build B rests on, and what its reader still trusts:
[`SECURITY.md`](SECURITY.md#what-a-proof-of-build-b-rests-on).

The overview is [`README.md`](README.md); set-up and tests are in [`BUILDING.md`](BUILDING.md); the commands in
full, and why the guest stops when it stops, in [`crates/README.md`](crates/README.md).

## Build B, the current design

Build B proves a model's forward pass with this project's own prover, beside the zkVM: the tensor proof. A guest
program in SP1 verifies it, and SP1 proves that run ([`docs/07-stage4-build-b.md`](docs/07-stage4-build-b.md)). What
is handed out is one compressed SP1 proof, about 1.3 MB, which needs no weights to verify. Since 11 Dec 2026 the guest
is one program for every model a description names: GPT-2 124M under the semantics `intgpt2-v1`, the integers of the
first design's program, and Gemma 3 270M and Llama 3.2 1B under theirs. On 12 Dec 2026 the program then recorded
proved one full request of each of the three on one H200 ([`research/runs/M32-h200.md`](research/runs/M32-h200.md)).
The program recorded on `main` from 13 Dec 2026 draws each coordinate of its challenges from three words of the
transcript and has proofs of work of 16 bits before the lookups' challenges and before each opening's queries
([`research/runs/M33-fix.md`](research/runs/M33-fix.md)); it proved GPT-2 124M's full request on one H200 the same day
([`research/runs/M34-h200.md`](research/runs/M34-h200.md)), the proof of the release `v0.2.0`, and its verifier
refuses the proofs of 12 Dec 2026, which verify at commit `61a87bc`. Since 18 Dec 2026 (milestone M37,
[`research/runs/M37-general.md`](research/runs/M37-general.md)) the program recorded on `main` lays the request's
columns out block by block and holds RMSNorm's quotient by form; no card has proved it yet, and its verifier refuses
M34's proof as another program's, which verifies at the tag `v0.2.0`. What follows is GPT-2 124M's.

**What its proof says** ([`specs/SPEC-0001-claim.md`](specs/SPEC-0001-claim.md), section 10):

- The model is named by `R`, the root of a commitment to the integer weights file, in place of the file's SHA-256,
  which names it in the first design's claim. Whoever has the file computes both with `tensor model-root`; that they
  are of one file is checked there, outside the proof. Publish both.
- After the claim, the public values hold `C`, 32 bytes of the tensor proof, and the SHA-256 of the model's
  description: one text file that gives the model's sizes and, slot by slot, which operation of the prover's library
  it uses ([`descriptions/README.md`](descriptions/README.md); GPT-2 124M's is `descriptions/gpt2-124m.txt`). Since
  11 Dec 2026 the guest program is one for every model a description names; the program recorded on 9 Dec 2026, of
  the proof that the draft of `v0.2.0` named until 13 Dec 2026, read the nine sizes instead, and that proof verifies at
  commit `a7ec9be`. The proof does not
  tie the description to `R`: a verifier compares its SHA-256 with that of the model it expects, and
  `tensor-model-verify` does (`REFUSED description`). A proof with another description over the same `R` would be a
  proof of another computation over the same weights. The library holds GPT-2's decoder and, since milestones M29
  and M30, the rotated decoders of Gemma 3 and Llama 3; a description that needs an operation it does not have is
  refused by the guest, naming that operation.
- It does not say that the float model you serve would give the same reply. The integer model picks the float
  model's top token at 98.13 % (GPT-2 124M), 95.85 % (Gemma 3 270M) and 96.88 % (Llama 3.2 1B) of the positions of
  20 short prompts (counts measured, percentages derived), not at all of them.

**Once per model**, with `crates/tensor-host` built ([`BUILDING.md`](BUILDING.md); it needs SP1's toolchain, or the
three guest files of a bundle, and protoc):

```
crates/tensor-host/target/release/tensor model-root out/gpt2-int.bin    # R, the file's SHA-256 and its sizes
```

It reads the model's description (the file the variable `DESCRIPTION` names, GPT-2 124M's by default), checks the
weights file against it, makes `R` by streaming from the file mapped into memory and saves it beside the file
(`out/gpt2-int.bin.r`, about 1 GiB whatever the model's size), where each request reads it back.

**Per request, on a machine with one NVIDIA card**, with `crates/tensor-host` built with the features `card,cuda`
(nvcc; [`BUILDING.md`](BUILDING.md), "Set up, M20 and M21", where `scripts/m20-gpu.sh` does all of it on a rented
card):

```
tensor card-prove out/gpt2-int.bin request.txt 28 full.proof full.claim      # the witness and the tensor proof, at a piece of 2^28
tensor card-sp1-prove out/gpt2-int.bin full.claim full.proof full.sp1 cuda  # SP1's compressed proof of the guest's run
```

**A session of requests, in one process** (since 15 Dec 2026), with the same build:

```
tensor card-session out/gpt2-int.bin 28 proofs cuda request-0.txt request-1.txt request-2.txt
```

It loads the weights file, `R`'s values and the saved `R` once, starts SP1's prover and sets up its key once, then
proves the requests one after another: for request K, the tensor proof and the claim (`proofs/K.proof`,
`proofs/K.claim`) as `card-prove` makes them, from the same functions, then SP1's proof (`proofs/K.sp1`) as
`card-sp1-prove` makes it. Each file is written under a temporary name and renamed, as soon as it is made, and the
line `RESULT card_session_request index=K ...` follows the three files of request K, so a caller can release each
proof while the next is made. The lines of each request are those of the two commands; its `commit_R_s`,
`R_values_s` and `setup_s` are 0, because that work is done once, on the line `card_session_setup`. The tensor
proofs are the same bytes as `card-prove`'s: held on the laptop with the host's build of the passes, for GPT-2 124M
on a request of 16 + 16 tokens, and with SP1's CPU prover as well for a small synthetic model
(`crates/tensor-host/tests/session.rs`; [`research/log.md`](research/log.md), 15 Dec 2026). `card-prove` and `card-sp1-prove` stay as they are.

**Two switches for a faster card** (since 17 Dec 2026). Both are variables of `card-prove` and `card-session`, and
both are off unless they are set:

| Variable | What it does | For |
|---|---|---|
| `CARD_TREES=card` | makes the Merkle trees on the card with SP1's permutation | every model |
| `CARD_WITNESS=card` | makes the witness on the card, a block at a time | GPT-2 124M; since 19 Dec 2026 also Llama 3's form (Llama 3.2 1B, Llama 3.1 8B), not yet run on a card; Gemma 3 270M keeps the CPUs' witness |

The tensor proofs are the same bytes with the switches on or off. On one H200 a session of five requests of 512 + 512
tokens took 52.373 s a reply with both on and 72.969 s with both off (derived from measured sessions, one each way;
[`research/runs/M36-h200.md`](research/runs/M36-h200.md)). Three things to know:
- The line `card_witness_by` says who made the witness: `made_by=table` is the card. If the card's witness does not
  hold, for example for a reply that is not the model's, `refused` says why and the CPUs make it again.
- With `CARD_WITNESS=card` the line `card_claim` says `outputs_equal_crates_model=not_compared`, because the integer
  model's forward pass is not run a second time. `reply_equal_request` is still checked.
- `tensor card-trees 24 24` compares the card's permutation and one tree with SP1's own on the CPUs. Run it once on a
  new machine.

**A third switch, for less of the card's memory** (since 18 Dec 2026). `CARD_MEMORY` is a variable of `card-prove`
and `card-session` too, off unless it is set:

| Variable | What it does | For |
|---|---|---|
| `CARD_MEMORY=all` | holds each value of the request at its class by form, and `R` as its int8 entries and a side table | every model; on a card, run on GPT-2 124M only |
| `CARD_MEMORY=N` | the same, with N of the model's blocks held at once; the card makes each other block again where a pass reads it | GPT-2 124M; since 19 Dec 2026 also Llama 3's form, not yet run on a card; with `CARD_WITNESS=card`, N below the model's blocks |

The tensor proofs are the same bytes in every setting. On one H200 a session of five requests of 512 + 512 tokens took
58.676 s a reply with `all` and 61.753 s with `2`, where the same machine took 53.712 s with the two switches above and
`CARD_MEMORY` off; the engine's peak on the card was 26,368 MB and 19,795 MB, where it was 36,884 MB (measured; one
session each way; [`research/runs/M38-h200.md`](research/runs/M38-h200.md)). It is for a request whose memory, not
its time, is what the card cannot give. The line `card_memory` gives the setting and, with `N`, how many times each
block was made.

**Writing the replies.** `tensor model-request` writes one request's reply with the integer model on one core. For
a session, this is how we write the replies: one `model-request` process for each reply, all at the same time, as
many at a time as the host has cores, then the proofs. Each reply is the same bytes whether it is written alone or
beside others: the integer model has no floating point and each process reads only its own prompt. The laptop wrote
five replies of 512 tokens both ways, and they were equal byte for byte ([`research/log.md`](research/log.md), 15 Dec
2026).

The tensor proof, 6,295,904 bytes for this request, stays with the prover; `full.sp1` is what a user gets. On CPUs
alone, `tensor model-prove` makes the same tensor proof at the same piece: the card's passes are held to it word for
word. The laptop proved GPT-2 124M's full request that way at a piece of 2^25
([`research/runs/M19-full.md`](research/runs/M19-full.md)); SP1's step on CPUs alone was not measured for it.

**Verify**, with Rust and nothing else: no weights, no tensor proof, no SP1 toolchain, no protoc.

```
cargo build --release --locked --manifest-path crates/tensor-model-verifier/Cargo.toml
crates/tensor-model-verifier/target/release/tensor-model-verify --proof full.sp1 --request request.txt --root <the published R>
```

It expects GPT-2 124M's description; `--description FILE` names another. The last line is `VERIFIED`, or `REFUSED`
with a word and the reason, among them `description` for a proof of another model's
description (the words: `crates/tensor-model-verifier/src/lib.rs`, `Refusal`). It checks one request: build B's guest
takes a batch of one. `scripts/verify-release-b.sh` runs it on the proof of the release `v0.2.0` (15 Dec 2026), at
that tag. Its proof is the one below, of the program recorded on `main` from 13 to 18 Dec 2026; until then the
release's draft named M27's proof, which verifies at commit `a7ec9be`, whose verifier compares the nine sizes.

**What it cost here.** One proof, made once on one rented NVIDIA H200 on 13 Dec 2026 with the program recorded on
`main` that day, then GPT-2 124M served on the same machine in 32-bit floats, the benchmark's way
([`research/runs/M34-h200.md`](research/runs/M34-h200.md); `python3 -I model/m34_h200.py`):

| GPT-2 124M, the full request, 512 + 512 tokens | Build B, one H200 | Grade |
|---|---|---|
| The tensor proof, its witness included | 39.508 s | measured |
| SP1's compressed proof of the guest's run | 27.048 s | measured |
| In all | 66.556 s | measured |
| Serving one reply on the same machine, in 32-bit floats, the benchmark's ladder | 0.013596 GPU-seconds: 4,895 times serving | measured; multiple derived |
| The benchmark's serving time for an H200, its run of 9 Dec 2026 in 32-bit floats | 0.013806 GPU-seconds: 4,821 times serving | asserted; multiple derived |
| The GPU while serving | 65.5 % in use on average over the ladder's samples with memory in use, every rung, loading and warming up included | derived |
| The tensor proof's file | 6,295,928 bytes | measured |
| SP1's proof | 1,276,795 bytes, SHA-256 `492416aac42ec150309a2ee47306c2c95707afb6c44735305910e4758b3ca4c0` | measured |
| Its verify call on the laptop | 0.026 s | measured |

- One run of each kind; the machine's control, SP1's smallest compressed proof, is in the record. Serving was the
  benchmark's way: vLLM 0.32.0 from its image, the engine's defaults and its four options, and its ladder of
  concurrency, with one switch added for the machine's driver; nothing was tuned, and a tuned set-up could serve
  faster, which would raise the multiples. The ladder's top rung, 2,048 requests at once, did not run: vLLM's server
  takes at most 1,024 prompts in one request, so the serving time is the benchmark's rule applied to the rungs 1 to
  1,024.
- Until 9 Dec 2026 the benchmark's serving time for an H200 was 0.010218 GPU-seconds, of a run in bfloat16; its run
  of 9 Dec 2026 serves GPT-2 124M in 32-bit floats, the precision of its release, and took 1.351 times as long
  (derived by `model/m27_card.py`).
- The multiples are of one request proved alone, without SP1's set-up of the key (12.313 s here, measured).
- Until 13 Dec 2026 this section gave M27's proof of 9 Dec 2026, of the program before, made on another H200
  (`research/runs/M27-h200.md`). A time of one machine is set beside another's only through their controls' ratio,
  as `research/runs/M34-h200.md` does for M32's run; an L40S's multiple divides by another serving time
  (`RESULTS.md`).
- No price is given ([`plan/DECISIONS.md`](plan/DECISIONS.md), D-014). The proof and the request are those of the
  release `v0.2.0`.

**Llama 3.1 8B Instruct, the model of the benchmark's rung of Llama 3.1 8B** (milestone M44, 21 Dec 2026;
[`research/runs/M44-instruct-8b.md`](research/runs/M44-instruct-8b.md)). From the pinned download to a proof, with
`crates/tensor-host` built as above, with the features `card,cuda` for the session:

```
scripts/m30-setup.sh 8b-instruct     # the copy the benchmark pins, no token: each of its ten files held to the benchmark's size and SHA-256
export DESCRIPTION=descriptions/llama-3.1-8b-instruct.txt
tensor model-root out/llama3-8b-instruct-int.bin                          # R, once; saved beside the file
tensor model-request out/llama3-8b-instruct-int.bin PROMPTS ID 512 512 > request-0.txt     # one greedy reply, on one core
CARD_TREES=card CARD_WITNESS=card CARD_MEMORY=21 CARD_SP1=overlap \
  tensor card-session out/llama3-8b-instruct-int.bin 28 proofs cuda request-0.txt request-1.txt request-2.txt request-3.txt request-4.txt
crates/tensor-model-verifier/target/release/tensor-model-verify --proof proofs/0.sp1 --request request-0.txt \
  --root 611d95693ec5e70dbedb350c0b929115963998395507c500ca76b16b27ac0541 --description descriptions/llama-3.1-8b-instruct.txt
```

- **The file and its root.** `out/llama3-8b-instruct-int.bin`, 8,038,383,436 bytes, SHA-256
  `160e55c916cf2321b0b3beeeca144e6012083dbe664c653488ea4bca12bfa5d5`; its `R` is
  `611d95693ec5e70dbedb350c0b929115963998395507c500ca76b16b27ac0541` (measured on the laptop; two conversions gave
  the same bytes, and the same build gave GPT-2 124M's and Llama 3.2 1B's `R` as an H200 machine had: the record).
  Publish both.
- **The description.** `descriptions/llama-3.1-8b-instruct.txt` has Llama 3.1 8B's fields but the model's name: the
  two models have one statement, and differ in their weights, which `R` names. A verifier of the Instruct model's
  proofs compares the SHA-256 of this file, `afb0b9454c7316e460bcf6fd5a70f5602abb7badd4462a9380f00100feda986d`.
- **PROMPTS** is a file of token ids in the form of `tests/prompts/llama3.prompts.tokens.txt`, a line `ID ids` a
  sequence; `model-request` takes the first 512 ids of the sequence `ID` as the prompt. Write the five replies at
  once, one process each ("Writing the replies", above).
- **The settings** are those of Llama 3.1 8B's sessions on one H200 in milestone M43
  ([`research/runs/M43-h200.md`](research/runs/M43-h200.md)): 21 of the 32 blocks held, so that the engine and SP1's
  server fit the card. There a reply of a session of five took 250.0 s with the set-up marked (the base model's
  weights; derived from the measured session). In the adapter's rehearsal on one rented H200 with 16 CPUs, the
  Instruct model's session of five gave 259.5 s a reply with the set-up held in, by the benchmark's formulas
  (derived; one session; [`research/runs/M44-instruct-8b.md`](research/runs/M44-instruct-8b.md), section 8).

## The first design, of the release `v0.1.0`

The first design proves the model as a guest program of SP1 that computes everything but the matrix products and
checks each of those against a hint ([`docs/02-designs.md`](docs/02-designs.md), "Design 2"). Its two published proofs,
of GPT-2 124M and Gemma 3 270M, verify at the tag `v0.1.0`; its programs, converters and verifiers stay on `main`.
What follows is how it is run.

### What a proof says, and what it does not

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

### The pieces, and which exist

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

### Once per model: the weights file and its commitment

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

### Per request: witness, prove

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

### Verify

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

Two real proofs to try it on are published with the release `v0.1.0`: `git checkout v0.1.0 &&
scripts/verify-release.sh` (`BUILDING.md`, "Verify the published proofs").

### What it cost here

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
  on the machine (the patch and the script are at commit `cc8f146`). It is not SP1's code and Succinct Labs has not reviewed it; the zkVM, its proof system and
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

At 4,821 times the cost of serving with build B for GPT-2 124M, and about 10^5 times with the first design, proving
every reply is not realistic. Two patterns are: prove a sample
of replies chosen after they were served, or prove a reply only when someone disputes it. **Neither is built or
measured here, and neither is a security claim.**

A real service would still need:

- sampling with a temperature (only greedy replies are proved);
- a decision on which requests go into one proof: batches are built (above), a policy for forming them is not;
- larger models (GPT-2 124M, Gemma 3 270M and, with build B, Llama 3.2 1B and Llama 3.1 8B were run; Llama 3.1 8B's
  full requests in sessions of five on one H200, [`research/runs/M43-h200.md`](research/runs/M43-h200.md); its cost
  with the first design is projected in `docs/02-designs.md`);
- zero knowledge, if the weights must stay hidden from whoever holds the proof;
- a written, reviewed soundness argument: build B states one conjectured bound (D-026,
  [`SECURITY.md`](SECURITY.md)), and the first design's check has a sketch (`SPEC-0002`, section 9);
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
- **Llama 3.2 1B**, **Llama 3.1 8B** and **Llama 3.1 8B Instruct** are Meta's models, released under Meta's Llama 3.2
  and Llama 3.1 Community License Agreements, each with Meta's acceptable use policy. `scripts/m30-setup.sh` downloads
  the first two from Meta's repositories and Llama 3.1 8B Instruct from the copy that the inference-proofs benchmark
  pins, each file held to the benchmark's size and SHA-256, and whoever runs that script is bound by those terms. The
  integer weights file is a modification of the model's weights; this repository distributes neither.

Naming a model here says which model was run; it suggests no endorsement by its maker.
