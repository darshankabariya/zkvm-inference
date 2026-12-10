# SPEC-0001. What an accepted proof states

Status: **Draft**, 20 Nov 2026; the batched claim of sections 2, 3 and 9 added at milestone M12, 28 Nov 2026;
section 10, the model commitment for build B, added on 7 Dec 2026, its first program recorded on 9 Dec 2026, and the
model's description in place of its sizes from 11 Dec 2026 (milestone M28). Not reviewed. It makes no security
claim. Its purpose is to pin down what the project is trying to prove so that designs can be compared against the
same statement.

## 1. Parties

- **Prover:** whoever ran the model and wants to show which reply it gave.
- **Verifier:** anyone. The verifier has no copy of the weights and no GPU.

## 2. Public inputs

| Input | Meaning |
|---|---|
| Program identity | the zkVM's commitment to the guest program (its image or verification key) |
| Model commitment | a hash or Merkle root of the integer weights and the model configuration |
| Semantics identifier | which integer forward pass is meant (version of the integer scheme) |
| Requests | how many, `N >= 1`, and their order (since milestone M12; before it one proof was about one request) |
| Prompt, for each request | the prompt token ids, or a hash of them |
| Reply, for each request | the reply token ids, or a hash of them |
| Decoding rule | greedy, in the first version |

## 3. Statement

> The reply is what the committed integer model returns for the prompt under greedy decoding. For every
> reply position t, the reply token at t is the arg-max of the logits that the integer forward pass produces
> at position t - 1 when it reads the prompt followed by the reply tokens before t.

The proof is made after the reply is known. Processing all positions in one pass with a causal mask gives the
same logits as decoding token by token, because the integer forward pass at a position depends only on the
tokens up to that position. The guest may therefore order its loops freely.

Every reply token is checked. An end-of-sequence token does not shorten the statement (this follows the
inference-proofs request).

**A batch.** One proof may state this for `N` requests on one model, each with its own prompt and reply:

> For every request `n` of the batch, the reply of request `n` is what the committed integer model returns for the
> prompt of request `n` under greedy decoding.

The requests are independent: each is read from an empty state, and no request's reply depends on another's tokens.
One model commitment and one semantics identifier hold for all of them. The statement names the requests in an
order, and the order is part of what is stated: a verifier that expects requests A and B in that order refuses a
proof of B and A, of A alone, or of A, B and A (section 9). One request is a batch of one, and nothing above this
paragraph changes for it.

## 4. What is not stated

- **Closeness to the original model.** The statement is about the integer model. How close its replies stay
  to the publisher's floating-point release is measured separately and reported as a fidelity figure. For
  the first integer model the measure is defined in `SPEC-0003`, section 10 (top-token agreement on a
  fixed prompt set), and what was measured is in `research/runs/M1-exit-test.md`.
- **Privacy.** zkVM proofs are generally not zero-knowledge (SP1's documentation says so of its own core
  proofs). In the first version the prompt and reply are public and nothing is promised about hiding the
  weights. Whether privacy enters the scope later is open (`docs/05-open-questions.md`, Q11).
- **Sampling.** Greedy decoding only.
- **Side channels, timing, and which hardware ran the model.**

## 5. Security

The soundness of an accepted proof is bounded by the weakest of:

1. the zkVM's proof system at its stated security level (and whether that level is proven or conjectured);
2. any probabilistic check done inside the guest (`SPEC-0002`), including the hash used to derive its
   challenge;
3. the binding of the model commitment.

Each release must state all three explicitly, as the publisher of the zkVM states them, and must say that
the guest code is unaudited until it is audited.

## 6. Trust base

- the zkVM's prover-independent verifier and its parameters;
- the guest program: the model's forward pass and the library it calls. This is the part a reviewer of this
  project must read;
- the procedure that turns published weights into the committed integer weights. A bug here affects
  fidelity and completeness, not soundness: a proof still shows the committed model's reply.

## 7. Size limits

Most zkVMs cannot hold a multi-gigabyte model in one guest, and some bound the length of one execution
(`docs/01-baseline.md` section 3.1). The statement may then be proved as several proofs, one per layer or
group of layers, each taking a hash of its input activations and producing a hash of its outputs. How those
proofs are joined into one statement is open (Q12).

## 8. Open points

(The batched claim as built is section 9.)

- The exact encoding of every public input. The first guest, built at milestone M2 in its plain mode,
  commits one encoding, written out in `crates/claim/src/lib.rs`: a mode field, the model commitment, the
  semantics identifier, the prompt and the reply as token ids. It is the encoding of that build, not a
  decision. That guest also commits a digest of the logits it computed, as an aid for testing it
  against the native forward pass; the digest is not one of the public inputs of section 2 and not part
  of the statement of section 3. It was the SHA-256 of the logits until milestone M7, and is since then
  the digest of `SPEC-0002`, section 6, the one the guest takes of its hints.
- Whether the model commitment is part of the program identity (weights compiled into the guest image) or a
  separate input that the guest hashes. The first guest takes the weights file as an input and hashes
  it; that is what was built, not a decision either.
- The join of several proofs (section 7).
- The acceptance level of fidelity, and whether the measure of `SPEC-0003`, section 10, is the one to
  hold a model to (`docs/05-open-questions.md`, Q22). The measure itself is defined there since
  22 Nov 2026.

## 9. The batched claim, as built at milestone M12

Milestone M12 (28 Nov 2026) built the batch of section 3 for both guest programs. This section says what was
built; like the encoding of section 8 it is what this build does, not a decision about the final form.

**The encoding** is written out at the top of `crates/claim/src/lib.rs`. All integers are little-endian unsigned
32-bit:

| Field | Bytes |
|---|---|
| version | 4: the number 2 |
| mode | 4: plain or checked; how the guest computed, not what is claimed |
| model commitment | 32 |
| length of the semantics identifier, then the identifier | 4, then at most 64 |
| number of requests `N` | 4: from 1 to 256 |
| for each request, in order: `P`, the `P` prompt token ids, `R`, the `R` reply token ids | 4 + 4 P + 4 + 4 R |

The guest reads these bytes as its first input, requires that nothing follows the last request, and commits the
same bytes as the start of its public values. After them it commits 32 bytes for each request, in order: a digest
of that request's logits, the test aid of section 8, which is not part of the statement.

**The version field.** The encoding before M12 had no version and began with the mode, 0 or 1. No claim of that
encoding begins with the 2 of this one, so each guest refuses the bytes of an old claim before it reads anything
else (measured in SP1's executor: `crates/sp1/tests/batch.rs`), and no proof of an earlier program can be taken
for a proof of this one: the programs differ, and so do their verifying keys.

**What a verifier checks.** As before M12: that the proof is a proof of the recorded program with exit code 0,
and that its public values are, byte for byte, the claim the verifier expects, followed by the digests. The
expected claim is now built from one request file for each request, in the order of the batch. Nothing else
about the verifier changed, and it still needs no weights, no hints and no prover. It prints every request it
accepts. What it refuses, beside what it refused before: another number of requests; a request that differs from
the expected one at its place, which covers two requests exchanged, one repeated, one left out and one token
changed; and bytes in which the number of requests does not fit the requests that follow, which are not a claim.

**What a batch does not state.** That the requests belong together in any way, that they are all the requests of
a session, or anything about requests that are not in it. Whoever relies on a proof of a batch learns what it
says of the requests it lists, in the order it lists them, and nothing more.

**What it is for.** Some costs of a proof are paid once however many requests it covers: the hash of the weights
file, the passes of the check over the weight matrices (`SPEC-0002`, section 10), and whatever the proof system
pays per proof. A batch spreads them over its requests. The measured figures are in
`research/runs/M12-exit-test.md`. Whether a benchmark counts a proof of several requests is that benchmark's
rule; what the inference-proofs documents say about it is in `research/evidence/benchmark-batching.md`.

## 10. For build B: the model commitment

**Written 7 Dec 2026; built by milestones M18 to M27; its first program recorded on 9 Dec 2026**: build B's guest of
a whole request of GPT-2 124M, `crates/tensor-model-guest`, recorded in `crates/tensor-model-verifier/program.txt`
with its file in `programs/tensor-model-guest`. The first design's two programs keep the model commitment of sections
2 and 9, the SHA-256 of the weights file (`plan/DECISIONS.md`, D-009), and their claims.
Build B is the tensor proof made beside the zkVM that the guest verifies (`plan/DECISIONS.md`, D-024 and D-025); how
it is built is in `docs/07-stage4-build-b.md`. This section makes no security claim.

**Why the commitment changes.** A guest of build B does not read the weights: it verifies a proof that opens a
commitment to them. Hashing the weights file in the guest for every request, as D-009 has it, would by itself cost
more prover gas than D-024 allows the whole verifier (`research/runs/M14-exit-test.md`).

**What is published for a model: three values.**

| Value | Bytes | What it is | Who can compute it |
|---|---|---|---|
| `H` | 32 | SHA-256 of the weights file, the commitment of D-009 | anyone with the file, with `sha256sum` |
| `R` | 32 | the root of the tensor commitment to the weights: the Merkle root over the encoded arrays of the file, laid out in a fixed order, with the constants the proof takes from them | anyone with the file, with a script of this repository; it uses no secret and no randomness |
| `id` | a short string | the identifier of the commitment and its version: field, code, rate, hashes and the order of the arrays. Another parameter or another order is another identifier, and another `R` | written down with the program |

`R` is defined only for a valid weights file (`SPEC-0003`, section 5.3, and `SPEC-0004`, section 5.3): whoever
computes `R` checks the file first, since the proof relies on the ranges a valid file keeps.

**The claim of build B.** The encoding of section 9 with a new version number. There is one encoding at a time:
the version says which.

| Field | Bytes |
|---|---|
| version | 4: the number 3 |
| mode | 4: the number 2 for build B (section 9's are 0 and 1); how the guest computed, not what is claimed |
| model commitment | 32: `R` |
| the rest | as in section 9 |

The guest reads `R` from the claim and verifies the tensor proof against it. It also reads the model's nine sizes,
as an input of its own: `n_layer`, `n_embd`, `n_head`, log2 of a head's size, `d_mlp`, the vocabulary, `n_ctx`, the
entries of the table `EXP` and log2 of those of `GELU`. It writes `id` from them (`Sizes::id`,
`crates/tensor/model/src/gpt2.rs`) and absorbs its SHA-256 into the proof's transcript first; the parameters of the
commitment and the layout of `R` are fixed by the program, and the sizes are not.

**What the guest commits.** A run that verified a whole proof commits, in this order: the claim's bytes as given;
`C`, 32 bytes, the root of the tensor proof's commitment to the request; the nine sizes as it read them, eight bytes
each, little-endian, in the order above. A run that stopped earlier commits nothing.

**What the reader of a proof checks.** SP1's verifier checks the program, exit code 0, and that the public values
are those the proof commits to. Then the reader compares the public values, in order:

1. the claim, byte for byte, against the claim it expects, which holds the `R` it expects;
2. `C`: taken as it is. Nothing is required of it, unless the reader has the tensor proof, whose header holds it;
3. the nine sizes, against the model's. For GPT-2 124M: 12, 768, 12, 6, 3,072, 50,257, 1,024, 22,528 and 14.

The third comparison is the reader's duty: nothing in the proof ties the sizes to `R`. The circuit reads one word of
the weights file's header, `ln_eps`, and the sizes set the shapes in which it reads the committed arrays, so a proof
with other sizes over the same `R` is a proof of another computation over the same weights
(`research/review-2026-12-09-verifier.md`, finding F1). The maintainer decided on 9 Dec 2026 to keep the guest as it
is and to write this duty here; the verifier of build B, `crates/tensor-model-verifier`, compares all three and
refuses other sizes (`REFUSED sizes`).

**What a proof of build B states about the model.** The statement of section 3, where "the committed integer
model" is the model whose arrays `R` commits to, read in the shapes of the nine sizes in the public values, under the
semantics identifier of the claim.

**What it does not state.** Anything about `H`. That `R` and `H` are of one file is checked outside the proof:
whoever has the file computes both from it, once per model. Whoever has no file relies on whoever published the
three values. `H` stays published so that a file can be checked against it with a standard tool, at no prover gas.

**Settled with the first recorded program, 9 Dec 2026.** The string of `id`, which `Sizes::id` writes from the
sizes; for GPT-2 124M's (`crates/tensor-model-verifier/tests/claim.rs` holds this line to the code):

```text
zkvm-inference build-b m18-model v1: Goldilocks, rate 1/2, columns of at most 2^24, rows SHA-256, tree and transcript SP1 6.10.0 Poseidon2; R: every array of an intgpt2 v1 weights file with n_layer 12, n_head 12, n_embd 768, n_ctx 1024, vocab 50257, d_mlp 3072, n_exp 22528, n_gelu 16384, each side cut into boxes by its binary digits, in the order of tensor_model::gpt2::weights
```

The command that computes `R` from a weights file, after checking the file: `tensor model-root WEIGHTS`
(`crates/tensor-host`), which prints `R`, the file's SHA-256 `H` and its sizes. For the integer GPT-2 124M of
`SPEC-0003`, `R` is `96361072cd714a5d92d06515d21a634db86b13127fc73b3372464f015e687777` and `H`
`9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a` (`research/runs/M27-h200.md`, the line
`RESULT model_root`). The first slice's `id` and its command `tensor root` (milestone M15) are a test program's and
settle neither.

**Changed with milestone M28, 11 Dec 2026: the model's description in place of its nine sizes.** Build B's guest
of a whole request is one program for every model a description names (`docs/07-stage4-build-b.md`, section 15). Its
program is recorded again (`crates/tensor-model-verifier/program.txt`, with its file in `programs/tensor-model-guest`);
the program of 9 Dec 2026, which reads the nine sizes, is at commit `a7ec9be`, where M27's proof verifies. What
changed, and nothing else of this section:

- **What the guest reads.** The model's description (`descriptions/README.md`, format 1), as an input of its own in
  place of the nine sizes: one text file that gives the sizes, the integer semantics and, slot by slot, which
  operation of the library the decoder uses. The guest takes the nine sizes from it (`Desc::gpt2_sizes`,
  `crates/tensor/model/src/desc.rs`) and writes `id` from them as before. A description of an operation this program
  does not prove is refused with that operation's name. The proof's format is version 6: its transcript takes the
  description's SHA-256 after the tokens and before `R` and `C`.
- **What the guest commits.** The claim's bytes as given; `C`; then the description's SHA-256, 32 bytes, where the
  nine sizes were.
- **What the reader of a proof checks.** The comparisons of this section, the third against the SHA-256 of the
  description of the model the reader expects. For GPT-2 124M it is
  `0f71adab7929bf10a3f51a5effdf0f4f54e27629003f5946b3007a0203a0e426`, the SHA-256 of `descriptions/gpt2-124m.txt`,
  whose nine sizes are those above. The third comparison stays the reader's duty, for the reason given above: a proof
  with another description over the same `R` is a proof of another computation over the same weights.
  `crates/tensor-model-verifier` compares the claim, `C` and the description (GPT-2 124M's unless `--description`
  names another file) and refuses another description (`REFUSED description`).
- **What a proof states about the model.** The statement of section 3, where "the committed integer model" is the
  model whose arrays `R` commits to, read in the shapes and the wiring of the description whose SHA-256 is in the
  public values, under the semantics identifier of the claim.

**Open.** Binding the description to `R` inside the proof, for example by committing its SHA-256 with the weights
once per model, so that the reader's third comparison is no longer needed: not planned; it changes the guest and its
key. Whether a proof, made once per model, that `H` and `R` are of one file is worth making: not planned.
