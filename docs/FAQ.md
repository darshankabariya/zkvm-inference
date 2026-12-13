# Questions and answers

The questions that came up while this research was done, each with the short answer and where the detail
lives. Grades are as defined in the top-level README. Costs are for Llama 3.1 8B unless stated, as a multiple
of serving cost. Llama 3.1 8B is Meta's model, released under Meta's Llama 3.1 Community License Agreement;
`scripts/m30-setup.sh` downloads it from Meta's repository, and whoever runs that script is bound by it.

## The problem

**Is the overhead of a zkVM really "a million times"?**
For this workload it is 20 to 1,000 times worse than that: 2 x 10^7 to 10^9 (derived). The million-fold
figure compares proving a program with running the same program natively. Against batched GPU serving there
is a second factor: running the forward pass as scalar instructions is itself about 2 x 10^5 times dearer
than serving it, before any proof. → `01-baseline.md`, sections 4.1 and 4.3.

**Can a faster zkVM fix that?**
No. At a target of 10,000 the prover may spend 57 ps of GPU time per multiply-add (derived). One committed
field element costs 134.7 ps in a GPU prover whose unit costs were measured, and ordinary code needs about
240 committed cells per multiply-add in SP1. The cost is per multiply-add, and there are 7.5 trillion of
them. → `02-designs.md`, "Why design 1 cannot reach 1,000 to 10,000".

**So is 1,000 to 10,000 possible at all for a zkVM?**
Not a complete no. 1,000 is out for anything that deserves the name general-purpose. The 10,000 end is not
excluded: design 3 is estimated within 2 to 15 times of it, and a zkVM about 13 times faster than
the best published rate read on 20 Nov 2026 would put designs 2 and 3 near it (projection). → `02-designs.md`.

## The three paths

**Which design needs no change to the zkVM?**
Design 2. The technique is a library inside the guest program. A new model is new guest code and nothing
else. → `02-designs.md`; the check itself is in `../specs/SPEC-0002-checked-matmul.md`. Tried once, at milestone
M10, with a second architecture (Gemma 3 270M, Google's model, released under the Gemma Terms of Use,
https://ai.google.dev/gemma/terms): nothing changed in the zkVM, the claim or the verifier, and the
library of the check gained two functions that take the sizes of the products from the model
(`../research/runs/M10-exit-test.md`).

**What does design 2 cost, and how is that known?**
For Llama 3.1 8B: 2.05 x 10^5 to 3.33 x 10^5 at the fastest published zkVM rate, 9.21 x 10^5 to
1.49 x 10^6 at SP1's (projected). It is made by counting: operations the guest must do, times cycles per
operation, over the prover's published speed, over the serving time. The operation counts and the serving
time are solid. The prover speeds are the vendors' own. The cycles per operation of the check and of the
hints were guesses until 22 Nov 2026 and are now measured, on a small model: design 2 was built for GPT-2
124M and run in SP1's executor, where one product of the check with its two challenges costs 18 to 20
cycles and one hinted value 15.13 (derived from measured cycles). One input is still a guess for Llama: 5
to 40 instructions per other value. Before the measurement the answer here was "about 10^5".
→ `02-designs.md`, the cycle table and the assumptions table; `../model/designs.py`.

**What did design 2 cost on the model it was built for?**
For GPT-2 124M and a request of 512 + 512 tokens: 22,108,731,834 cycles in SP1's executor (measured, 22 Nov
2026), where design 1 projects to 8.60 x 10^11, 38.9 times more. At SP1's published rate that would be 47
GPU-minutes per reply (projected). Two shorter requests were proved on a rented L40S on
22 Nov 2026: 16 + 16 tokens in 1048.124 s and 64 + 64 in 1441.584 s (measured), whose rates put 512 + 512
tokens at 7,108 s and at 7,025 s by cycles (projected). Then, on 23 Nov 2026, the full request itself was
proved on the same kind of machine: 6358.076 s of proving (measured), 0.895 and 0.905 times those two
projections (derived). That is another card than the published rate's, so it neither confirms nor corrects
the 47 minutes. Against serving: GPT-2 124M was served with vLLM on the same model of card on 23 Nov 2026,
at 0.0310 GPU-seconds per reply of 512 + 512 tokens at full load (derived from measured runs), so proving the
full request took 2.05 x 10^5 times serving it, one L40S over one L40S (derived). Serving was not tuned, the
float model was served and the integer one proved, and the proving time leaves out generation; see
`../research/runs/serving-time.md`. No security claim is made for the check. → `02-designs.md`, "A small first target"; `05-open-questions.md`,
"What milestone M3 measured", "What part B of milestone M5 showed" and "What milestone M6 showed".

**What does design 3 cost?**
2 x 10^4 to 1.5 x 10^5 at the fastest published rate, up to 6.5 x 10^5 at SP1's (rough estimate). This is a
lower bound: it prices the precompile at zero and leaves out the hints and the hashing, which design 3
still pays. The gain over design 2 is limited, because once the matmuls are checked the other values and
the hashing weigh as much as the check: on GPT-2 124M the other values are 38.08 % of design 2's cycles
and the hashing 14.03 % (derived from the run of 22 Nov 2026). → `02-designs.md`.

**Can design 2 be upgraded to design 3 later?**
Yes. Design 3 is design 2 with the inner-product routine replaced by a call. The integer model, the hints,
the challenge derivation, the check logic and the tests stay. Three things change: a zkVM with the precompile
is needed; the precompile must do field arithmetic, since the check multiplies by large random numbers; and
the security statement then also depends on the new circuit. Design 2 also measures what share of the cycles
are inner products, which says whether design 3 is worth building. → `02-designs.md`, "From design 2 to
design 3".

**What do the provers already on the benchmark stand at?**
The benchmark's release v1.0 (runs to 16 Nov 2026) lists two hand-built systems, measured by the benchmark:
62,160 on Llama 3.1 8B and 1,317 on Llama 4 Maverick, a different and larger model. This repository's figures for
Llama 3.1 8B are estimates (design 2: 2.05 x 10^5 to 3.33 x 10^5 at the fastest published zkVM rate, projected),
and its measured figures are of other models on another card, so neither is set against the benchmark's measured
figures as a comparison. What a zkVM-based prover aims at is generality: one prover for any model, including
models no hand-built system covers. Systems with no figure on the benchmark are not discussed here.

**Is design 4 still a general-purpose zkVM?**
That is the open question about it. The zkVM then proves only the order of calls, and dedicated circuits
prove the tensor work. What keeps it distinct from an operation-library prover is the fallback: an operation
with no precompile still runs as ordinary code. → `02-designs.md`, "Design 4".

## Prior art

**Is the idea new?**
No. The architecture is known as "glue and coprocessor" (2024). A June 2026 paper proposes a zkVM with
machine-learning precompiles for training verification. The random-projection check is standard inside
circuits for machine learning. → `03-prior-art.md`.

**If it is straightforward, why has nobody built it?**
Not known. What can be said: no built and measured version was found in a short search. Three plausible
reasons, which are opinion and not evidence: zkVM teams are funded to prove blockchain blocks; GPU zkVMs
became fast enough only recently; and the expected result is slower than the best hand-built provers, so the
value is generality rather than a headline number.

## Constraints

**Does the model have to be integer? Can a zkVM not do floating point?**
In practice it has to be integer, for two reasons. First, none of the six zkVMs proves floating-point
instructions natively; where floats are supported they are emulated in software (RISC Zero's documentation
gives 60 to 140 cycles per basic operation, against 1 or 2 for integers). Second, the random-projection check
needs exact arithmetic: floating-point rounding depends on the order of additions, so a correct result would
fail the check. The June 2026 paper gives the same reason for sampling entries instead. Every hand-built
prover on the benchmark also proves an integer or quantised version. → `02-designs.md`, "Why integers".

**Why GPT-2 124M first?**
It is small (its integer weights file is 128.1 MB), permissively licensed, and projected at 10 to 47 minutes
of GPU time per reply under design 2, from its measured cycles and the published prover rates. When it was
chosen, the benchmark's GPT-2 rung had no system on it; on 4 Dec 2026 the benchmark ran three sessions of
this repository's first design there, on its H200 (`../research/runs/fidelity-gate.md`). → `02-designs.md`,
the GPT-2 table.

**How close is the integer GPT-2 to the original?**
On 20 short prompts written for this repository, it has the original's top token at 1,050 of 1,070
positions, 98.13 % (counts measured on 22 Nov 2026, percentage derived). That is one measure on a small
text, and not the benchmark's fidelity figure. Which level is enough is undecided.
→ `05-open-questions.md`, "What milestone M1 measured".

**Why SP1?**
Least friction for design 2, not highest speed: 64-bit registers, enough address space for a whole model, no
stated limit on one execution, a published cost model, and a CUDA prover. ZisK is the alternative; OpenVM is
the better home for design 3. Its licence ("MIT OR Apache-2.0", GPU prover included) was read and its
executor was run on the development machine at milestone M0, at milestone M2 it executed the integer
GPT-2 on a short request, at milestone M3 the checked guest on a full one, and at milestone M4 the
checked guest on changed inputs. Its CPU prover proved the checked guest on a small synthetic model at
part A of milestone M5, and its GPU prover proved it on GPT-2 124M, on two short requests (16 + 16
and 64 + 64 tokens), at part B, and on the full request of 512 + 512 tokens at milestone M6.
→ `04-zkvm-choice.md`.

**Has anything been run inside a zkVM?**
Yes, in SP1's executor, which runs a guest and counts its instructions without proving anything. On
22 Nov 2026 a guest computed the whole integer forward pass of GPT-2 124M for 16 prompt and 16 reply
tokens as ordinary code (design 1) and gave the same integers as the native code: 24,147,804,228 cycles,
7.2 per multiply-add over the whole run (cycles measured, the ratio derived). That is the baseline the
checked guest of design 2 is measured against. The same day the guest ran in its second mode, design 2:
it computed no matrix product, took each one as a hint and checked it by a random projection, and gave
the same integers in 3,260,186,740 cycles, 7.41 times fewer than that first guest took and 7.40 times fewer
than the same program takes in its plain mode; a full request of 512 + 512 tokens took
22,108,731,834 cycles (measured; the ratios derived). The executor proves nothing; the proof is the next
question. The check comes with no security claim: its argument is a sketch.
→ `05-open-questions.md`, "What milestone M2 measured" and "What milestone M3 measured".

**Has anything been proved?**
Four things. First, on 22 Nov 2026 (part A of milestone M5), a run of the checked guest on a synthetic model
with random weights, 4 prompt and 5 reply tokens, 597,503 cycles, with SP1's CPU prover on a laptop. The
proof has 1,272,695 bytes, took 37.281 s to make, and a verifier that has no weights, no hints and no
prover accepted it in 0.03 s (measured). The verifier refused each of 14 changed cases for the reason
expected, among them a claim with another mode, model commitment, semantics identifier, prompt token or
reply token, changed public values, a changed and a truncated proof, a proof of another program, and a
proof of a run that stopped (measured). That says nothing about GPT-2, does not predict a GPU, and is no
security claim: a proof that was refused shows that this change was refused.

Second, part B: the same guest on GPT-2 124M, 16 prompt and 16 reply tokens, with SP1's CUDA prover on one
rented NVIDIA L40S, made on 22 Nov 2026 and recorded on 23 Nov 2026. The proof has 1,272,787 bytes, took
1048.124 s to make, and the verifier accepted it on the laptop against the recorded model commitment and
refused each of 10 changed cases for the reason expected (measured).

Third, in a second run the same day, the same guest on GPT-2 124M with 64 prompt and 64 reply tokens: a proof
of 1,273,171 bytes in 1441.584 s, accepted on the laptop, with the same 10 changed cases of it refused
(measured).

Fourth, at milestone M6 on 23 Nov 2026, the full request of 512 prompt and 512 reply tokens, on a rented machine
of the same kind: a proof of 1,276,755 bytes in 6358.076 s of proving, accepted on the laptop, with the same 10
changed cases of it refused (measured). Of GPT-2 that is one proof of each of three requests, made once, and
no security claim. → `05-open-questions.md`, "What part A of milestone M5 showed", "What part B of milestone
M5 showed" and "What milestone M6 showed".

**What happens when the guest is given something false?**
In each of the 27 cases that were tried, it stopped and said why. That is a statement about those cases,
not about every false input. On 22 Nov 2026 the checked guest was run in SP1's executor on GPT-2 124M
with one thing changed at a time (milestone M4). A changed weight, 3 cases, each one flipped bit of the
weights file: the hash of the file was no longer the commitment, and the guest stopped there, before it
loaded the file, read a hint or made a check. A changed hint, 15 cases: where one value was changed, or
two were exchanged, the check of that value's own product failed (for an exchange, of the first of the
two), and the guest named its product, block, head and position; where the hints were too short or too
long, the guest stopped at the count of the hints, before any check. A changed prompt or reply token,
3 and 6 cases: with the old hints, the first check that reads the token's position failed; with hints
made again honestly for the changed claim, every check passed, and the rule that each reply token must
be the model's top token stopped the guest. In all 27 cases the guest ended with the exit code of a
panic and committed nothing (measured).
Three things to keep in mind. These are tests of a guest in an executor, not of a proof. A changed input
that was refused shows nothing about the inputs that were not tried, so none of this is a security
claim. And the guest cannot refuse a claim about another model: change a weight and the commitment with
it, and the run passes, with the other commitment in its public values; it is the verifier who must
compare the commitment with the published one.
→ `05-open-questions.md`, "What milestone M4 showed"; `../crates/README.md`, "Tamper tests".

## Build B: questions from 8 Dec 2026

Questions a reader asked on 8 Dec 2026 about build B, built for GPT-2 124M: a tensor proof made beside the zkVM,
which a guest program in SP1 checks (`07-stage4-build-b.md`). Each answer is from the code and the records. No
security claim is made for either design: the soundness argument is not written (roadmap item 5), and `SPEC-0002`,
the first design's check, is a draft.

**How does this repository's fidelity figure differ from the benchmark's matched prefix?**
They count different things. This repository's figure is top-token agreement with teacher forcing: the integer
model and the float one (PyTorch, float32) read the same text, and a position agrees when their top tokens are the
same. For GPT-2 124M, 1,050 of the 1,070 positions of 20 short prompts written for this repository agree, 98.13 %
(counts measured on 22 Nov 2026, percentage derived). The benchmark's check has the model write its own greedy
reply of 512 tokens to each of its 15 prompts and scores a reply by its matched prefix, the leading tokens equal
to the reference reply, the float model's in `llama.cpp` with 32-bit floats: one differing token ends the score.
The integer GPT-2 124M scores 238.7 of 512 on average (counts measured on 9 Dec 2026, mean derived). That is read
against the benchmark's controls: its 8-bit copy of the float model scores 38.1 on the same prompts, and its bar,
a copy with every fourth block dropped, 34.4 (counts measured, means derived). The row is above the bar (p =
1/4096, derived), so the check holds; the benchmark grades it "Mostly met", its word. Build B proves the same
integer model, but the benchmark has run no session of it, and its teacher-forced agreement, outside the check,
was not measured here. → `../research/runs/fidelity-gate.md`; `../research/evidence/benchmark-fidelity-gate.md`.

**Which field are build B's challenges drawn from, and what does the transcript take before the first one?**
The extension of degree 2 of Goldilocks (2^64 - 2^32 + 1, by x^2 = 7), not the base field. The transcript is a sponge
over SP1's Poseidon2 on KoalaBear, its precompile in the guest. Each coordinate of a challenge was two words of its
state, below 2^63, so challenges were not uniform in the field; since 13 Dec 2026 (milestone M33) each coordinate of
the whole request's challenges is three words, w0 + q w1 + q^2 w2 reduced modulo the field's prime, q being
KoalaBear's, and a proof of work of 16 bits stands before the lookups' challenges and before each opening's queries
(`../crates/tensor/model/src/draw.rs`; why: `../research/soundness-terms-build-b.md`, section 7). The slice's and the
block's proofs keep two words a coordinate and no proof of work. Before the first challenge it takes, in this order:
SHA-256 of `id`, a text naming the commitment's parameters, the layout of `R` and the model's sizes; log2 of the
positions, of the reply and of the exceptions; the piece (log2 of the most lookups one argument holds); the prompt's
length and tokens, then the reply's; `R`, the weights' root, from the claim; `C`, the request's root, from the proof;
since 13 Dec 2026, then the nonce of the lookups' proof of work. Since 11 Dec 2026 it takes, after the tokens and
before `R`, the SHA-256 of the model's description (`descriptions/README.md`), from which the guest takes the sizes.
The review of 9 Dec 2026 found that nothing in the proof ties the nine sizes, then an input of the guest, to `R`: the
reader compares them with GPT-2 124M's, as build B's verifier did (F1; `SPEC-0001`, section 10). The same holds of the
description that replaced them: the reader compares its SHA-256, and the verifier does. It found nothing that follows
from the sponge's lack of length or domain separation, from challenges that are not uniform or from a slight bias of
the query positions; that is a reading, not an argument, and any argument about the parameters would have to count
them (F6). `../research/soundness-terms-build-b.md` lists those terms on formulas that are conjectured for this
protocol; it is no argument either. Whether degree 2 is enough is an open question (Q30 of `05-open-questions.md`).

The first design works modulo 2^61 - 1 and makes every check twice, with two challenge vectors. Its guest hashes
all its hints first, then takes each challenge entry as 61 bits of a SHA-256 of the seed, the vector's label and
the entry's place; the seed is a SHA-256 of a tag, the model commitment, the semantics identifier, the requests'
lengths and tokens, and the hints' Poseidon2 digest. → `../crates/tensor/model/src/verify.rs` (`start`);
`../crates/tensor/verify/src/sponge.rs`, `field.rs`; `../research/review-2026-12-09-verifier.md`;
`../specs/SPEC-0002-checked-matmul.md`, sections 3 and 6.

**Is the arg-max proved?**
Yes: in both designs the arg-max is part of what is proved. In build B it is a relation of the tensor proof, at
every token of the vocabulary and every position before a reply token. Each logit is rounded and clamped to 32
bits as `SPEC-0003` says; the logit at the reply's token is picked out with the reply tokens' indicator, which the
verifier computes itself; two cells of 16 bits, each held to its range by a lookup, hold that logit less each
token's, less 1 more for a token of smaller id. So no logit is above the reply token's and none of a smaller id
equals it: the reply token is the first of the largest, the tie rule of `SPEC-0003`, section 4.10. A reply token
changed in the claim and the proof, its logit made the largest of its row, was refused (M24's case 44 of 47, on 16
+ 16 tokens; a refused case shows that this change was refused, and nothing about changes that were not tried). In
the first design the guest computes the logits, whose products `SPEC-0002` checks, then the arg-max in plain code,
which also keeps the first of the largest: a reply token that is not the top token stops the guest, and SP1's
proof covers that run. → `../crates/tensor/model/src/kinds.rs`; `../research/runs/M24-guest.md`;
`../crates/guest/src/main.rs`.

**Why can the proof check the whole sequence in one pass, without a KV cache?**
Because the reply is known when the proof is made, and a position's logits depend only on the tokens up to it
(`SPEC-0003`, section 4.11): one forward pass over the prompt and the claimed reply, with causal attention, gives
at every position the logits of decoding token by token, and the greedy statement of `SPEC-0001`, section 3, asks
only that each reply token be the top token of the logits before it. In build B a block's scores are one tensor
over the position looked at, the position looking and the head; at 1,024 positions the pairs are cut into 16
squares of 256 by 256, and the 10 on or under the diagonal are committed. Inside a square on the diagonal a public
mask, `[j <= r]`, which the verifier evaluates itself, keeps a pair's relations where it is 1 and forces the
pair's exponential and weight to 0 where it is 0; a weight of 1 from position 0 to the later position 1 was
refused (M24's case 35, which shows only that this change was refused). The first design checks the scores of
positions `0..t` only (`SPEC-0002`, product 2).

Neither recomputes the prefix for each reply token: each position, and each pair it attends to, is worked once, as
this repository's cost models count decoding with a cache; build B also commits the masked pairs of its diagonal
squares, as zeros. The scores are 42.9 % of build B's cells at 512 + 512 tokens (derived, `../model/stage4_b.py`).
No record sets this attention against serving's: the serving times measured here are of whole requests in vLLM,
which keeps its own KV cache. → `../specs/SPEC-0001-claim.md`, section 3; `07-stage4-build-b.md`, section 3;
`../crates/tensor/full/src/block.rs` (`Scores`); `../research/runs/serving-time.md`.

**What does the gas of build B's verifier grow with?**
On the three proofs measured, more with the proof's shape, its lookup arguments and the request's columns, than
with the request's length. On the card's proof of 512 + 512 tokens, in the form of one tree a lookup argument at a
piece of 2^28 (27 arguments), SP1's executor reports 150,963,988 PGU for the recorded guest program (measured),
159,705,017 with the input rows (derived): SP1's estimate of its prover's work, not a proving time. By stage
(measured): the zero-checks, one sumcheck a domain, 39,235,457; the batching, every claim on a commitment reduced
to one point, 28,971,544; the opening of the request, whose 203 queries each hash two rows with SHA-256 and check
Merkle paths of height 24 and folds with Poseidon2, 23,889,936; the claim and the building of the statement (198
domains, 102 products), 21,327,772; the lookup arguments, a tree each, layer k a sumcheck of k rounds, 19,852,327;
the opening of `R`, 13,323,091; the products, 4,359,750. The input rows add 1.387 PGU a byte the guest reads
(derived). The guest hashes no weights file: it opens `R` at 203 queries, where hashing GPT-2 124M's weights file
would add 1.80 x 10^9 PGU a request (projected).

The same program on the laptop's proofs, in the same form (totals with the input rows, derived; stages measured):
16 + 16 tokens at a piece of 2^22, 27 arguments, 123,950,269 PGU; 512 + 512 at 2^25, 180 arguments, 251,418,499,
its lookup arguments 84,078,218 against 19,852,327 at 2^28. Between those two the request's opening grows with its
columns, 4 and 211 (12,817,962 and 23,889,613 PGU), while `R`'s stays (13,274,105 and 13,325,098). The tokens
enter as 4 bytes each of the claim, in the transcript and in the indicators the verifier evaluates, a part not
measured apart. Open: fewer lookup arguments, and building one block's domains once for all twelve (proposed, not
estimated). → `../research/runs/M24-guest.md`; `../model/m24_guest.py`;
`../research/review-2026-12-09-verifier.md`; `../model/m14_verifier.py`.

## Judgement

**What would make this not worth doing?**
Any of: the integer model cannot reach usable fidelity; measured cycles for design 2 come out more than ten
times above the estimate; the in-guest randomness cannot be given a sound argument. The first two have a
stop rule in `../plan/BUILD-PLAN.md`. The first did not fire at milestone M1 on its working threshold of
80 %; what counts as usable is still to be decided. The second did not fire at milestone M3: the measured
cycles are inside the estimate. The third has no stop rule: the plan's working rule for it is that no
security claim is made and `SPEC-0002` stays a draft until a person has reviewed it. It is untouched: the
argument has not been written.

**What is the best realistic outcome?**
A measured, open implementation of design 2 on a real small model, with an honest cost per reply and tamper
tests. That would be an implementation and a measurement of a known idea, not a new idea.
