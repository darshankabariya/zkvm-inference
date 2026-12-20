# Security

**No security claim is made for this code.** The specification of the check inside the guest programs
(`specs/SPEC-0002-checked-matmul.md`) is a draft that nobody else has reviewed, its soundness argument (section 9) is a
sketch, and nothing here is audited or deployed. `VERIFIED` means that SP1's verifier accepts a proof for the recorded
guest program and that its public values are the claim, nothing more.

## What a proof of build B rests on

**Build B is transparent: no setup produced a secret, and anyone with a proof file and the verifier can check a
proof.** The verifier is `crates/tensor-model-verifier`, which embeds SP1 6.10.0's verifier; it needs no weights
and no GPU.

Besides the code being correct, a proof rests on cryptography alone:

- **Two hash functions, taken as ideal**: SHA-256 as a random oracle, and the permutation of Poseidon2 over KoalaBear,
  as SP1 6.10.0 computes it, as a random permutation. They make the commitments (Merkle trees) and the transcript from
  which every challenge is drawn (Fiat-Shamir), in the tensor proof and in SP1's proof.
- **Reed-Solomon codes**: the proximity properties of Reed-Solomon codes in the unique-decoding regime, on which the
  openings of the tensor proof and those of SP1's proof rely.
- **No trusted setup.** No key or parameter was made by anyone in secret. SP1's keys for the recorded guest program
  are computed from the program file by anyone who builds it, and `program.txt` records their hash. The proof is
  SP1's compressed proof: no Groth16 or PLONK wrap is used, and the verifier refuses one.

What a reader of a proof still trusts:

- **The verifiers' code**: SP1 6.10.0's verifier, and this repository's verifier and guest program, as written.
  This repository's code has not been audited; SP1's audits were not examined here.
- **The weights file**: that the file behind `R` is a valid weights file. Several of the statement's gadgets are
  exact only for a valid file, and whoever computes `R` checks the file first (`specs/SPEC-0001-claim.md`, section
  10; review F5, [`research/review-2026-12-09-verifier.md`](research/review-2026-12-09-verifier.md)).
- **The reader's own comparisons**: that the claim's `R`, prompt and reply are the ones the reader expects, and that
  the model's description, by its SHA-256, is that of the model the reader expects (review F1). The proof does not
  tie the description, which fixes the model's sizes, to `R`; `tensor-model-verify` compares it.

**The conjectured bound** (D-026, taken by the maintainer on 14 Dec 2026). For the program recorded at milestone M33
(not M30's, whose proofs milestone M32 made) and one proof of one request of 512 + 512 tokens of GPT-2 124M, Gemma 3
270M or Llama 3.2 1B, a classical prover that makes at most Q calls to the hash functions is accepted while the
statement's relations or lookups do not hold for the claim, `R` and `C` with probability at most
Q x 2^-100.25 + Q^2 x 2^-247.9 + e_SP1, where e_SP1 is SP1's part as SP1 6.10.0's code states it, Q x 2^-100 for its
queries (with it, Q x 2^-99.12) and no figure for its other rounds: conjectured, on the two hash functions taken as
ideal and the proximity of Reed-Solomon codes, above, and on build B's protocol, as composed, having these terms and no
others, which is not established in writing; assuming the statement's design, a valid weights file and the reader's
comparisons, above (derived by `python3 -I model/soundness_bound_b.py`; written out in
[`research/soundness-bound-build-b.md`](research/soundness-bound-build-b.md)). A quantum prover is not treated.

For Llama 3.1 8B and Llama 3.1 8B Instruct, whose description is Llama 3.1 8B's but for the model's name, and the
program recorded on `main` since milestone M37, the same expression is Q x 2^-100.25 + Q^2 x 2^-247.9 + e_SP1: its
largest term each opening's queries, no term under 100 bits, and every other term summed 2^-100.46 (derived by
`python3 -I model/m44_bound.py` from the census of their statement in
[`research/runs/M44-instruct-8b.md`](research/runs/M44-instruct-8b.md), section 6; conjectured on the same basis and
the same assumptions as above). Llama 3.1 8B and Llama 3.1 8B Instruct are Meta's models, released under Meta's Llama
3.1 Community License Agreement; whoever runs `scripts/m30-setup.sh` is bound by it.

Build B's stated soundness level is this conjectured bound: its basis is heuristic, and no written argument yet
covers its protocol as composed (D-029). The first design's proofs, of the release `v0.1.0`, are SP1 compressed proofs too; the check inside their
guest program is the draft `SPEC-0002`.

## What to report, and where

- **Most flaws can be ordinary issues.** A case that a guest accepts and must not, a verifier that accepts what it
  should refuse, an error in the specification: open an issue, ideally with a failing test (`CONTRIBUTING.md`, "A
  flaw in the check, the guest or the verifier"). Public discussion is how the check gets reviewed.
- **Report privately** what you would rather not post: for example a way to make the verifiers of a release accept a
  claim that is false for its published proofs, or a secret or personal data found in the repository or its history.
  Use GitHub's private vulnerability reporting: the "Report a vulnerability" button under the repository's
  "Security" tab, https://github.com/darshankabariya/zkvm-inference/security/advisories/new. The answer comes through
  the same report.

## Versions

The latest release and `main`. A proof verifies only against the guest program that made it, so a flaw in a guest
program is fixed by a new program, a new key and new proofs; the earlier release's proofs keep verifying with the code
of its tag.

## Not in scope here

SP1 itself (its zkVM, proof system, verifier and GPU prover) is Succinct Labs' work: report flaws in it to SP1's
maintainers, https://github.com/succinctlabs/sp1. The models are their makers'.
