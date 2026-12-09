# The fidelity check of the inference-proofs benchmark, as read

Read on 9 Dec 2026 for item 4 of [`plan/ROADMAP.md`](../../plan/ROADMAP.md), the benchmark's fidelity gate. The
question: what must the replies of a proved model do to pass the benchmark's fidelity check, and does applying it
need anything that is not public?

**Short answer.** The check, FIDELITY, is one of the six checks a row of the benchmark must pass. It scores each of a
row's 15 proved replies by its matched prefix: how many of its leading tokens equal those of the reference reply,
which the original model gives in `llama.cpp` (32-bit floats for GPT-2). The check holds when the row scores above a
bar, the best of several copies of the model damaged on purpose, by a paired sign-flip test at alpha 0.05. A
separate grade, the Fidelity petal, then places the row against honest copies: "Met" above the midpoint between a
second run of the reference and its 8-bit copy, "Mostly met" above the midpoint between the 8-bit and 4-bit copies,
"Partly met" otherwise. The definition is public, and so is every reply that the GPT-2 rung needs: the check can be
applied to GPT-2 124M without the benchmark's help, and this repository did so ([the record](../runs/fidelity-gate.md)).
The benchmark has no rung for Gemma 3 270M, so for that model there is nothing to apply it to. Nothing in this
repository is submitted to the benchmark by this reading, and the words "Met", "Mostly met" and "Partly met" are the
benchmark's grades, not this repository's.

## What was read

| Document | Where | Version read |
|---|---|---|
| RFC-0018, the level 1 ladder: its section "Fidelity" (FI-1 to FI-16) and the petal "Fidelity (`faithful_model`)" (FM-1 to FM-7) | https://github.com/ai-verification-observatory/inference-proofs/blob/bf33f0435c5ca79c7b49a33fe9bd4ac9da02d041/rfcs/0018-level-1-ladder.md | commit `bf33f043` (4 Dec 2026, 16:10 UTC), at which the file had last changed in commit `81d7c6f1` (4 Dec 2026, 15:14 UTC); SHA-256 `c58d0dc2…d013`; "Created: 2026-11-10" |
| The level file: the GPT-2 rung, its controls, the test's settings | `levels/L1.yaml`, same repository and commit | SHA-256 `6b7b0a06…aa3e` |
| The GPT-2 rung's fidelity run: the reference's replies and those of seven controls | `preview/fidelity/gpt-2/`, same commit; added by commit `fefaa368` (4 Dec 2026, 14:30 UTC) | the SHA-256 of each file is in [`scripts/fidelity-gate.py`](../../scripts/fidelity-gate.py) |
| The three sessions of this repository's first design that the benchmark ran on its H200, with their claimed outputs | `preview/zkvm-inference/slot-1/` to `slot-3/`, same commit | the same |
| The site's data files | `web/app/data/view.json` and `web/app/data/prover.json`, same commit | SHA-256 `7b9fb6b9…d157` and `4f310e20…b76f` |

The files were read in a clone of the benchmark's public repository, fetched on 9 Dec 2026: its default branch was
then at commit `5063f86d` (4 Dec 2026, 23:45 UTC), and none of the files above differs there from `bf33f043`. The
two sections of RFC-0018 named above were read in full; the rest of the RFC was not. The benchmark's code was read
in one place, where the RFC's text points to it: how a row's replies are put in the order of the prompts
(`session_replies` and `row_replies` in `harness/src/iproofs/fidelity.py`). This repository's arithmetic,
[`model/fidelity_gate.py`](../../model/fidelity_gate.py), was written from the RFC's text, not from that code; it
visits the sign vectors in the order of a Gray code where the benchmark's code counts them by sums.

## The definition

Paraphrased; the words in quotation marks are the RFC's.

| Rule | What it says |
|---|---|
| The prompts | Each rung has 3 sessions of N requests; GPT-2's has N = 5, so 15 prompts of 512 tokens with a greedy reply of 512 tokens. The prompts are cut from eight books in the public domain in the United States (the benchmark's `workloads/prompts/`) at offsets drawn from a public randomness beacon round named in the level file. Session k answers prompts 5(k-1) to 5k-1 |
| FI-1, the reference | The publisher's original weights, converted to GGUF at the level's pinned commit of `llama.cpp` (32-bit floats for GPT-2) and run greedily on the rung's 15 prompts for 512 tokens, the end-of-text token ignored |
| FI-2, the controls | Run the same way on the same prompts. For GPT-2 the level file names three honest controls, a second run of the reference (`rerun`), and the 8-bit and 4-bit copies `Q8_0` and `Q4_K_M`, and four damaged ones: `Q3_K_S`, `Q2_K`, a copy with every fourth block dropped, and a smaller model (DistilGPT2) |
| FI-3, the score | "for each reply, the count of leading tokens matching the reference reply (0 to 512)" |
| FI-4, the test | "a paired one-sided sign-flip test over per-prompt score differences using the mean difference as test statistic". For n ≤ 20 every one of the 2^n sign vectors is enumerated; the p-value counts the vectors that reach at least the observed mean difference, ties included. "A scores above B" when p < 0.05 |
| FI-5, the bar | "among damaged controls beaten by every honest control, the one with the highest mean score". With none, the rung has no bar and FIDELITY is undecided for every row |
| FI-6, the state | A row's replies are "the claimed outputs from accepted proofs across its three counted sessions". FIDELITY is "`held` if the row scores above the bar, `failed` if the bar scores above the row, and `undecided` (`not resolved`) otherwise" |
| FI-7, KL divergence | Not part of the gate. Measured by `llama.cpp` on a system's committed weights file when `llama.cpp` can load it; this repository's integer weights file is not one it loads, and the benchmark's page says "not measured" for its row |
| FI-10 to FI-16 | A second measure, teacher-forced agreement, and a second KL divergence: not part of the gate. Not used here |
| The petal | Two thresholds from the honest controls: `T_green = (mean(rerun) + mean(Q8_0)) / 2` and `T_upper = (mean(Q8_0) + mean(Q4_K_M)) / 2`. A row is "shown above" a threshold when FI-4's test on `d_i = 2·s_i − (a_i + b_i)` gives p < 0.05, a and b the scores of the threshold's two controls |
| FM-1 to FM-7 | FIDELITY failed: "Failed". Undecided: "Not decided". A claim that allows tokens other than the model's top token: "Partly met". A threshold missing: "Partly met". Shown above `T_green`, the fidelity run made one request at a time (`slots == 1`): "Met". Shown above `T_upper`: "Mostly met". Otherwise: "Partly met" |

## What it means here

- **The gate is on the replies, not on the proof.** FIDELITY reads the claimed outputs of accepted proofs. The
  replies are those of the integer GPT-2 of [`SPEC-0003`](../../specs/SPEC-0003-integer-gpt2.md), whose
  implementations agree bit for bit, so they can be made on any machine; the record finds the laptop's replies equal
  to the claimed outputs proved on the benchmark's H200, token for token.
- **It is another measure than this repository's fidelity figures.** The 98.13 % and 95.85 % of the README are
  top-token agreement with this repository's float reference, with teacher forcing, over this repository's own
  prompts. The gate compares free-running greedy replies with `llama.cpp`'s, on the benchmark's prompts, by the
  length of the common beginning: one differing token ends a reply's score.
- **The bar is relative.** Whether a row passes depends on the controls' replies, which the benchmark made with
  `llama.cpp` on its own machine, one H200, on 4 Dec 2026. The record uses those replies as published and makes no
  control of its own; quantized copies run elsewhere need not give the same replies.
- **Gemma 3 270M has no rung.** The level file at `bf33f043` has three rungs, Llama 4 Maverick, Llama 3.1 8B and
  GPT-2. There are no prompts, reference replies, controls or bar for Gemma 3 270M, and making them would be
  defining a rung, which is the benchmark's to do. Gemma 3 270M is Google's model, released under the Gemma Terms
  of Use (https://ai.google.dev/gemma/terms); whoever runs `scripts/m10-setup.sh` is bound by them.
- **Item 4's stop rule is not met.** The definition is public and the GPT-2 rung's data are public; nothing private
  of the benchmark's is needed.
