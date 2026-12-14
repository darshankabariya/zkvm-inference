# 03. Prior art

Searched 20 Nov 2026: eight web searches, a GitHub code search, six pages read in full or in part. This is
not exhaustive, and closed work is invisible. A search that finds nothing is not proof that nothing exists.

## Short answer

None of the ideas in `02-designs.md` is new. The architecture behind designs 3 and 4 has a well-known name.
What was not found is a built and measured implementation of design 2 or 3 on a general-purpose GPU zkVM for
a real language model.

## The named architecture: glue and coprocessor

Vitalik Buterin, "Glue and coprocessor architectures", 2 Sep 2024
(https://vitalik.eth.limo/general/2024/09/02/gluecp.html). The post observes that AI workloads are "mostly
matrix multiplication", and that provers for general virtual machines already work this way: "you identify
the specific expensive operations that make up the bulk of the computation (often that's hashes and
signatures), and you create specialized modules to prove those operations extremely efficiently. And then you
just combine the inefficient-but-general RISC-V proving system and the efficient-but-specialized proving
systems together". Designs 3 and 4 are this pattern applied to tensor operations.

All six zkVMs studied here ship precompiles for hashes, curves or big integers. None ships a matrix or
inner-product operation (checked for SP1 and OpenVM; not checked in detail for the others).

## The closest paper

Pierre Peigné-Lefebvre, Ky Nguyen, Paul Wang, "Zero knowledge verification for frontier AI training is
possible", arXiv 2606.05433 (June 2026), https://arxiv.org/abs/2606.05433 . All figures below are the
paper's own estimates (asserted).

- A zkVM "with native BF16/FP32 precompiles"; RISC Zero is the reference and "the architecture is not coupled
  to this choice".
- The guest "does not re-execute, but verifies hints by calling precompiles against Merkle-committed values
  ... This reduces cost by roughly five orders of magnitude versus full re-execution. The pattern is standard
  in ZK-ML".
- A multiply-accumulate precompile at about 90 constraints, an activation table of 2^16 entries at about 15
  constraints per element, an assumed prover rate of about 10^6 constraints per second per GPU.
- It targets training and real floating-point arithmetic, so it samples output entries rather than using the
  random-projection check: "Freivalds and sumcheck fail under non-associative floating-point rounding".
- It is a blueprint with estimates and a list of open problems, not an implementation.

How this project differs: inference rather than training; integer arithmetic, where the random-projection
check does apply; and the aim of a measured implementation on an existing zkVM.

## A built system with tensor instructions

Jolt Atlas (ICME Labs), arXiv 2602.17452, 19 Feb 2026, https://arxiv.org/abs/2602.17452 . It extends the Jolt
proving system "by replacing the RISC-V instruction set architecture with ONNX computational graphs". Its
paper reports, on a MacBook Pro M3: a 0.25M-parameter nanoGPT proved in about 14 s, and GPT-2 (125M) with
stage times of about 7.5 s witness, 3.5 s commitment and 16 s sumcheck (asserted; the input length was not
checked here). It is the nearest built relative of design 4. It gives up ordinary code as a fallback, so an
operation it does not support cannot be proved (inferred here from the abstract's description; not verified in
its code).

## The random-projection check inside machine-learning proofs

The check (Freivalds, 1977) is standard inside circuits for machine learning:

- EZKL references it in its einsum code (GitHub code search for "freivalds" in `zkonduit/ezkl`: 9 files).
- The open-source SASH zk-inference-prover references it throughout (68 files in the same search).
- Inference Labs' zkml-blueprints lists a write-up of a Freivalds-based matmul (seen in the search of
  20 Nov 2026; no link or commit was kept, so this line has no source to check).
- The same search finds no mention in `risc0/risc0`, `succinctlabs/sp1` or `openvm-org/openvm`.

## Operation-library provers

These aim at "any model built from supported operations" without a VM: EZKL, DeepProve, ZKTorch, zkPyTorch,
JSTprove, LuminAIR, Remainder. They are the established route to generality. An unsupported operation needs
new prover code: that is how a library of operations works in general, and is not a finding about each of the
seven. They are named from the search of 20 Nov 2026. Of the seven, EZKL's code was searched (above) and
DeepProve's README was read (below); the documents of the other five were not read, and no source is given for
them here.

DeepProve's README (https://github.com/Lagrange-Labs/deep-prove, branch `master`, README last changed in
commit `9d1a53e`, 26 May 2026; read 27 Nov 2026) says that it proves full LLM inference with sumchecks and
logup GKR, and lists as "Confirmed working models: **GPT-2**, **Gemma 3**, **Llama 2**". Its table of headline
numbers, on "a 24-core / 504 GB CPU server", gives for GPT-2 at a sequence of 512 tokens a proving time of
7.6 minutes and a proof of 10.7 MiB, and for Gemma 3 at 512 tokens 19 minutes and 27 MiB (asserted by that
README; not reproduced here; which sizes of the two models it means was not read). So the two models that this
repository proved in a zkVM have also been proved by a purpose-built prover, in far less time by its own
account. The two are not a comparison of like with like: another prover design, other hardware, another
request shape (this repository's full request is 512 prompt and 512 reply tokens), and one side's figures are
self-reported. What this repository tests is a different thing, how far a general-purpose zkVM can be taken.

On 7 Dec 2026 the designs of eight provers, seven of them of model inference, were read for build B of Stage 4 (stage 3
since 14 Dec 2026, D-027): how
each chooses
its field, keeps its integers exact, commits, proves a matrix product and a lookup, and uses the card. No figure of
their speed was taken. The reading is `../research/evidence/stage4-b-readings.md`; what build B takes from each is
credited in `07-stage4-build-b.md`, section 10.

## Integer-only inference

Every proof of inference runs an integer or quantised version of the model, so this project needs one too.
Integer-only inference is an established field with its own literature: for transformers, I-BERT
(arXiv 2101.01321) for encoders, FQ-ViT (arXiv 2111.13824) for vision models, and I-LLM (arXiv 2405.17849)
for large language models, on top of the integer-arithmetic-only scheme of Jacob et al. (arXiv 1712.05877).
A short look on 21 Nov 2026 found none of them usable as it stands for the first build: each needs
training or fine-tuning, or targets another kind of model, or is not defined exactly enough to be
implemented twice with the same integers. The integer GPT-2 of `../specs/SPEC-0003-integer-gpt2.md` was
therefore defined here from the same known parts; nothing in it is new. What was read of each paper, and
what was not: `../research/evidence/integer-schemes.md`.

## Related, different setting

- Maverick, arXiv 2609.10264 (9 Sep 2026): delegation of matrix-vector products for private inference, with
  checking by the client. A two-party protocol, not a proof for third parties.
- zkVC, arXiv 2504.12217 (16 Apr 2025): fewer constraints for matmul at circuit level.

  These three lines say what each paper is about as its abstract has it; this file does not record that more
  than the abstracts was read. The links are in `06-sources.md`, "Prior art".
- "A Separation Principle for Lookup-Based zkML", ePrint 2026/1390: per-lookup proving cost in one-hot lookup
  arguments depends on the access pattern, not on the function looked up.

## Leads not opened

- Brevis describes its Pico zkVM as "glue-and-coprocessor" (press coverage only; primary documents not read).
- RISC Zero 1.2, "application-defined precompiles" (December 2024): the page returned 404 on 20 Nov 2026.
- powdr "autoprecompiles" on OpenVM (22 Sep 2025): generated precompiles for hot basic blocks, "close to 4x
  reduction on average" in trace cells (quoted in `research/evidence/openvm-findings.md`; not re-read).

## What was not found

- A guest library that checks matmuls by random projection on an unmodified general-purpose zkVM.
- A measured cost for a language model proved that way on a GPU.
- A matrix or inner-product precompile in SP1, OpenVM, RISC Zero, ZisK, Airbender or Jolt.
- Any zkVM row on the inference-proofs benchmark.

## Consequence

A public write-up must not present the idea as new. The contribution on offer is an implementation and a
measurement, with these sources cited.
