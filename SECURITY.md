# Security

**No security claim is made for this code.** The specification of the check inside the guest programs
(`specs/SPEC-0002-checked-matmul.md`) is a draft that nobody else has reviewed, its soundness argument (section 9) is a
sketch, and nothing here is audited or deployed. `VERIFIED` means that SP1's verifier accepts a proof for the recorded
guest program and that its public values are the claim, nothing more.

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
