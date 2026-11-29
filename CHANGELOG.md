# Changelog

What each release holds. Every figure is from a record of this repository, with its grade; `RESULTS.md` has them
all, milestone by milestone.

## v0.1.0 (not released yet)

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
