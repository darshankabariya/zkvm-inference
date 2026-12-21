# zkvm-inference v0.3.0

Build B's proofs of Llama 3.1 8B in sessions of five requests on one H200, with the guest program recorded since
milestone M37, and Llama 3.1 8B Instruct, the model of the inference-proofs benchmark's 8B rung.

## What is new since v0.2.0

- The guest program of milestone M37 (`programs/tensor-model-guest`, `crates/tensor-model-verifier/program.txt`, its
  key's hash `0x00b544c0...2f941a`). The verifier of `v0.2.0` refuses this release's proofs as another program's, and
  this release's refuses `v0.2.0`'s.
- Llama 3.1 8B's full requests in sessions of five on one H200 (M42, M43): 250.0 s a reply with the session's set-up
  marked apart, 5,798 times the benchmark's serving time (derived from measured; the base model's weights;
  `research/runs/M43-h200.md`).
- Llama 3.1 8B Instruct, the model of the inference-proofs benchmark's 8B rung (M44,
  `research/runs/M44-instruct-8b.md`): its download from the copy the benchmark pins, its integer weights file and `R`;
  the rehearsal of the benchmark's adapter on one rented H200, a session of five proved and verified, 259.5 s a reply
  with the session's set-up held in (derived by the benchmark's formulas; one session); and the benchmark's top-token
  check of fifteen replies, 97.32 % of fresh positions, "Mostly met" as this repository reads the standard (derived).
  The benchmark's own runs decide the figures it states.
- The memory designs A to D (M37 to M40), the batching fix (M41), and R's copy once a session with SP1 beside the next
  tensor proof (M43).

## What a proof states

Build B's stated soundness level is this conjectured bound: its basis is heuristic, and no written argument yet
covers its protocol as composed. (`SECURITY.md`; for Llama 3.1 8B: Q x 2^-100.25 + Q^2 x 2^-247.9 + e_SP1.)

## Assets

None. The rehearsal's five proofs of the Instruct model, 1,276,797 bytes each, are not published with this release: a
release proof comes with a script that verifies it against its tracked request, as `scripts/verify-release-b.sh` does
for `v0.2.0`'s proof, and this release has none yet. `v0.2.0`'s proof verifies at the tag `v0.2.0`.

## The models' terms

Llama 3.1 8B and Llama 3.1 8B Instruct are Meta's models, released under Meta's Llama 3.1 Community License
Agreement; whoever runs `scripts/m30-setup.sh` is bound by it. GPT-2 124M, Gemma 3 270M and Llama 3.2 1B as in
`v0.2.0`'s notes. Naming a model says which model a proof is about, and suggests no endorsement by its maker.
