# Changelog

What each release holds. Every figure is from a record of this repository, with its grade; `RESULTS.md` has them
all, milestone by milestone.

## Not released: after v0.2.0

- **Every challenge from three words, and proofs of work of 16 bits** (milestone M33, 13 Dec 2026; `RESULTS.md`,
  milestone M33; `docs/07-stage4-build-b.md`, section 16). After `research/soundness-terms-build-b.md` listed the
  tensor proof's error terms, on formulas that are conjectured for this protocol, each coordinate of a challenge of
  the whole request is drawn from three words of the transcript, where it was two, and a proof of work of 16 bits
  stands before the lookups' challenges and before each opening's queries, in the verifier, the CPU prover and the
  card's passes. The proof's version is 7, with three tamper cases more for each model (53, 58 and 56). The guest
  program is recorded again: the verifier of `main` refuses the proofs of M30's program, M32's among them, which
  verify at commit `61a87bc`. On the laptop's CPU, GPT-2 124M's request of 16 + 16 tokens took 0.9999 times the build
  before's time and its guest 1.0034 times the gas, where 241 queries in place of the proofs of work took 1.1509 times
  the proof's size and 1.0452 times the gas (derived); the exit test of the whole request passed. No proof of this
  program on a card yet; no security claim.
- **What a proof of build B rests on** (13 Dec 2026; `SECURITY.md`). A section that says it: two hash functions taken
  as ideal, SHA-256 as a random oracle and SP1's Poseidon2 permutation as a random permutation; the proximity of
  Reed-Solomon codes in the unique-decoding regime; no trusted setup, since no Groth16 or PLONK wrap is used. Anyone
  with a proof file and the verifier can check a proof. What a reader still trusts: the verifiers' code (this
  repository's is unaudited; SP1's audits were not examined); the weights file's validity (review F5); and the
  reader's own comparisons of `R`, the request and the description (review F1). No security claim; `README.md` and
  `INTEGRATION.md` point to it.
- **Three models on one H200** (milestone M32, 12 Dec 2026, run before M31; `RESULTS.md`, milestone M32). One full
  request of 512 + 512 tokens of GPT-2 124M, Gemma 3 270M and Llama 3.2 1B proved on one rented H200 with the program
  M30 recorded, in 66.088 s, 121.051 s and 204.320 s with SP1's part, and each model served on the same machine in
  bfloat16: 4,900, 6,195 and 12,665 times that serving (derived; one proof each, vLLM untuned); GPT-2 124M's 4,787
  times the benchmark's serving time (asserted). `tensor card-prove`, `card-sp1-prove` and `card-sp1-verify` take any
  model a description names, `tensor model-memory` counts the card's memory before a run (`model/m32_plan.py`), and
  `model/m32_h200.py` derives the run's figures (`research/runs/M32-h200.md`). GPT-2 124M could not be served in
  32-bit floats there. No guest program changed. Gemma 3 270M is Google's model, released under the Gemma Terms of Use
  (https://ai.google.dev/gemma/terms); Llama 3.2 1B is Meta's, released under Meta's Llama 3.2 Community License
  Agreement; whoever runs `scripts/m10-setup.sh` or `scripts/m30-setup.sh` is bound by them.
- **The benchmark's serving time for an H200** (12 Dec 2026; `RESULTS.md`, the status of 12 Dec 2026). The
  multiples over it divide by its run of 9 Dec 2026, which serves GPT-2 124M in 32-bit floats, 0.013806
  GPU-seconds a reply, where they divided by its run of 4 Dec 2026, in bfloat16, 0.010218 (both asserted): each
  is 1.351 times lower for that reason alone, the proof of v0.2.0's 4,812 times where it was 6,501 (derived).
  Nothing was proved again.
- **Llama 3.2 1B through the library** (milestone M30, 11 Dec 2026; `docs/07-stage4-build-b.md`, section 15). The
  integer Llama 3, `SPEC-0005` (a draft), with its converter and forward passes; the integer Llama 3.2 1B's top token
  is the float model's at 96.88 % of the prompts' positions (counts measured; `research/runs/M30-llama3.md`). The
  rotated template of M29 takes Llama 3's form, chosen by the description's semantics, and a request reads `R`'s
  values from the mapped weights file, the proof the same bytes as with `R` laid out. One guest program reads every
  model's description; it is recorded again (M29's is at commit `65cc899`; no SP1 proof was made of either). On the
  laptop's CPU Llama 3.2 1B's request of 16 + 16 tokens took 208.236 s and its guest 157,719,700 PGU (measured), its
  53 tamper cases refused; GPT-2 124M took 1.0031 times the build before's time, its proofs the same bytes (derived),
  and the exit test of the whole request passed again with the program (`research/runs/M30-general.md`). Llama's full
  request, like Gemma's, is for a rented card, after the short request on the laptop. Llama 3.2 1B and Llama 3.1 8B
  are Meta's models, released under Meta's Llama 3.2 and Llama 3.1 Community License Agreements;
  `scripts/m30-setup.sh` downloads them, and whoever runs that script is bound by them.
- **Gemma 3 270M through the library** (milestone M29, 11 Dec 2026; `docs/07-stage4-build-b.md`, section 15). A second
  template of build B's library, for the decoders whose queries and keys are rotated, proves Gemma 3 270M with
  `SPEC-0004`'s integers: RMSNorm with its gain plus one, the rotation with two bases, the sliding window, the gated
  MLP with GELU's tanh form, and the forms of GPT-2's operations that only GPT-2's were built in, each a module. One
  guest program reads either model's description; it is recorded again, so the proofs of M28's program verify at
  commit `72f5df1`. On the laptop's CPU its request of 16 + 16 tokens took 95.575 s and its guest 197,613,735 PGU
  (measured; `research/runs/M29-gemma3.md`); GPT-2 124M took 0.973 times the build before's time, its proofs the same
  bytes (derived), and the exit test of the whole request passed again with the program, its full request in
  2,004.4 s (measured; `research/runs/M29-general.md`). Gemma's full request was not run: its derived peak memory
  does not fit beside the laptop's other programs. Gemma 3 270M is Google's model, released under the Gemma Terms of Use (https://ai.google.dev/gemma/terms);
  `scripts/m10-setup.sh` downloads it, and whoever runs that script is bound by them.
- **One prover for many models** (milestone M28, 11 Dec 2026; `docs/07-stage4-build-b.md`, section 15). Build B's
  prover goes through a library of operations, one module each, and reads the model's description
  (`descriptions/`), made from its `config.json`; its guest is one program for every model a description names, and
  commits the description's SHA-256 where it committed the nine sizes. `R` is made by streaming from the weights file
  and saved once per model. GPT-2 124M is the only model it proves; the descriptions of Gemma 3 270M, Llama 3.2 1B
  and Llama 3.1 8B are written, and their operations are next. On the laptop GPT-2 124M took 0.996 times the build
  before's CPU time on both requests and 1.001 to 1.002 times its guest's gas (derived; `research/runs/M28-compare.md`).
  Which models the library is to cover: `docs/08-model-coverage.md`. The program is new, so the proof of `v0.2.0`
  verifies at commit `a7ec9be`, where the tag `v0.2.0` belongs.

## v0.2.0, not released yet (build B, 7 to 9 Dec 2026)

The second design, build B (`plan/DECISIONS.md`, D-024 and D-025; `docs/07-stage4-build-b.md`): this project's own
prover makes a proof of the tensor work of GPT-2 124M's forward pass beside the zkVM, a program in SP1 6.10.0, as
released, verifies that proof, and SP1 proves the program's run.

- **Built in steps**, each with its record under `research/runs/` (`RESULTS.md`, milestones M14 to M27): the pieces
  of a proof verifier measured in SP1's guest (M14); one matrix product and one lookup (M15); one block (M17); a whole
  request of 16 + 16 tokens (M18); the full request of 512 + 512 tokens on a laptop's CPU (M19), then on one NVIDIA
  L40S and one NVIDIA H200, and faster there (M20 to M27).
- **One proof**, to be published as the release's asset when it is made, and not tracked
  (`release/v0.2.0/SHA256SUMS`, `release/v0.2.0/NOTES.md`): GPT-2 124M's full request in 66.433 s on one rented
  NVIDIA H200 with 15 CPUs (measured, one proof; `research/runs/M27-h200.md`). That is 4,812 times the serving time
  that the inference-proofs benchmark gives for an H200, 0.013806 GPU-seconds, of its run of 9 Dec 2026 in 32-bit
  floats, which is asserted (6,501 times over its run of 4 Dec 2026, in bfloat16, which it replaced), and 4,817 times
  serving measured on the same machine in bfloat16, 0.013791 GPU-seconds, with a serving set-up that was untuned and did
  not fill the card (both derived by `model/m27_card.py`).
- **Its own verifier.** Build B's guest program is recorded (`programs/tensor-model-guest`,
  `crates/tensor-model-verifier/program.txt`), and `scripts/verify-release-b.sh` will verify the proof on a laptop,
  once the release is made, with `crates/tensor-model-verifier`: no GPU, no weights, no SP1 toolchain. The model's
  nine sizes in the public values are the reader's to compare: nothing in the proof ties them to the weights
  (`SPEC-0001`, section 10).
- **The served model and the proved one.** The float GPT-2 124M was served; its integer version (`SPEC-0003`) was
  proved. On the benchmark's own fidelity check, as this repository reads it, the integer replies pass and are rated
  "Mostly met", not the top rating (`research/runs/fidelity-gate.md`).
- **Which program the tag marks** (13 Dec 2026). The draft names M27's program, at commit `a7ec9be`. Milestone M33
  changed the whole request's draws, each coordinate of a challenge from three words of the transcript, and added
  proofs of work of 16 bits before the lookups' challenges and before each opening's queries: the changes that section
  7 of `research/soundness-terms-build-b.md` names, after that note listed the tensor proof's error terms on formulas
  that are conjectured for this protocol. The program is recorded again (`research/runs/M33-fix.md`,
  `research/runs/M33-general.md`). `release/v0.2.0/NOTES.md` recommends tagging M33's program, which needs a proof of
  it first, made on a GPU; the tag is the maintainer's.
- **No security claim.** Build B's checks are this repository's own design, and nobody outside the project has
  audited them or the code; the project's own review of the verifier is `research/review-2026-12-09-verifier.md`.

Pull-request numbers #1 to #32 in the commit messages and in the entries of `research/log.md` dated 7 to 10 Dec 2026
refer to the private development copy where this work was done, not to this repository.

## v0.1.0 (30 Nov 2026)

The first public state of the repository: a prover of LLM inference built as programs for an unmodified zkVM,
SP1 6.10.0 (commit `d83ed91`), with no change to the zkVM, its proof system or its verifier.

- **Two models.** Integer versions of GPT-2 124M (`specs/SPEC-0003-integer-gpt2.md`) and Gemma 3 270M
  (`specs/SPEC-0004-integer-gemma3.md`, Draft), each with implementations that agree bit for bit. Top-token agreement
  with the float models: 98.13 % and 95.85 % of the positions of 20 short prompts (derived from measured counts).
  Gemma 3 270M is Google's model, released under the Gemma Terms of Use (https://ai.google.dev/gemma/terms);
  whoever runs `scripts/m10-setup.sh` is bound by them.
- **The checked guest.** Each guest program takes every matrix product as a hint and checks it by a random
  projection (`specs/SPEC-0002-checked-matmul.md`, Draft); several requests can share one proof.
- **Two verifiers** (`crates/verifier`, `crates/verifier-gemma3`) that need no GPU, no weights, no hints and no
  prover.
- **Two proofs** of the full request of 512 + 512 tokens, one per model, published as assets of the release, not
  tracked (`release/v0.1.0/SHA256SUMS`, `release/v0.1.0/NOTES.md`): 2,466.357 s and 4,340.115 s of proving on one
  rented NVIDIA L40S (measured, one proof each; `research/runs/M12-full-requests.md`).
  `scripts/verify-release.sh` verifies both on a laptop.
- **What a proof costs.** The lowest multiple of serving cost on the full request is 8.02 x 10^4 for GPT-2 124M
  (an earlier program, served on another machine) and 1.11 x 10^5 for Gemma 3 270M (derived; `README.md`,
  `RESULTS.md`).
- **No security claim.** The specification of the check is a draft that nobody else has reviewed, and the code is
  unaudited (`SECURITY.md`).
