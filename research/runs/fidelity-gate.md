# Item 4: the integer models against the benchmark's fidelity check: record

Date: run on 9 Dec 2026 on the laptop. **Result: the integer GPT-2 124M passes the fidelity check of the
inference-proofs benchmark. Its 15 replies to the benchmark's prompts match the reference replies for 238.7 of 512
leading tokens on average (measured counts, derived mean), above the bar, the copy of the model with every fourth
block dropped (34.4), with p = 1/4096 (derived): FIDELITY held. The benchmark's Fidelity petal for these replies is
"Mostly met": they are shown above `T_upper` (37.1, p = 1/2048) and not above `T_green` (275.0, p = 0.71). The
laptop's replies are the claimed outputs of the three sessions that the benchmark proved on its H200 on 4 Dec 2026,
token for token (15 of 15), and every figure the benchmark published for that row is the one derived here
(`python3 -I model/fidelity_gate.py --check`). Gemma 3 270M was not measured: the benchmark has no rung for it.** This
is the exit test of item 4 of [`plan/ROADMAP.md`](../../plan/ROADMAP.md), with GPT-2 124M alone; the definition, as
read, is in [`research/evidence/benchmark-fidelity-gate.md`](../evidence/benchmark-fidelity-gate.md).

## What ran

- **The command:** `python3 -I scripts/fidelity-gate.py --prompts FILE --fetch`, from the root of this repository at
  commit `e64df93`, after `cargo build --release` there. Its steps are in the script's opening comment: it downloads
  the benchmark's files of the GPT-2 rung at the benchmark's commit `bf33f043` (4 Dec 2026, 16:10 UTC) and holds
  each to its SHA-256; holds the prompts file to the digest that the benchmark's fidelity run records, and the
  weights file to the model commitment that the benchmark's three sessions name; runs `intgpt2 greedy --new 512` on
  the 15 prompts, one at a time; and counts each reply's matched prefix against the reference reply (FI-3).
- **The prompts file:** the benchmark's 15 prompts of its GPT-2 rung, 512 token ids each, made on 1 Dec 2026 with
  the benchmark's own command, `iproofs level prompts gpt-2 --out DIR`, in a checkout of its repository. It is not in
  this repository: its texts are not this repository's. Its SHA-256, `bd61e348…83a9`, is the `prompts_digest` of the
  benchmark's fidelity run at `bf33f043`, so it is the file the benchmark used.
- **The machine:** the laptop, an Apple M4 Pro with 14 CPUs and 24 GiB of memory, macOS 15.6.1; Rust 1.100.0.
- **What it cost:** 51.97 s for the 15 replies of 512 tokens (measured, one run); 0 GPU-hours.

## The script's output

Every line as the script printed it; `model/fidelity_gate.py` reads the lines `SCORES`, `ALPHA`, `EXACT_UP_TO`,
`SLOTS` and `SAME`. The counts are measured. `laptop` is this machine's replies, `sessions` the claimed outputs of
the benchmark's three sessions in the order of the prompts, and the other seven are the benchmark's controls, in the
order of its level file, with their kind and recipe as the level file gives them.

```text
SHA256 6b7b0a069f46a5d6646e3768b57d0b77c01492ea12e80f639b59cb3d819aaa3e levels/L1.yaml
SHA256 a0e977dd1d3aa4d652e83d2c3be958c28e222fff2d91f81dd6960a4334488b9b preview/fidelity/gpt-2/fidelity-run.json
SHA256 765bd1a99d3771b3ce43b7eae253951a1785b0bcec6be1b37198d53a6c933e49 preview/fidelity/gpt-2/replies/reference.jsonl
SHA256 765bd1a99d3771b3ce43b7eae253951a1785b0bcec6be1b37198d53a6c933e49 preview/fidelity/gpt-2/replies/reference-2.jsonl
SHA256 f67b2c151fcd82b404a1e24a7d3871517fd50fff467216548f9536b2141061dd preview/fidelity/gpt-2/replies/q8_0.jsonl
SHA256 f7e8ffc337a90a8bbb13b5a6ebbe16c8dd929946bed2a2e85c1bce064cdbb46d preview/fidelity/gpt-2/replies/q4_k_m.jsonl
SHA256 3c309f214ac0b6f8d20b22c9abec10e0cc69a972465f8d5f636264b1db43e6a3 preview/fidelity/gpt-2/replies/q3_k_s.jsonl
SHA256 af97904f5c689b1223e5f768a78c250da70723a7cd6eb5fa2e74ce091cd98c9f preview/fidelity/gpt-2/replies/q2_k.jsonl
SHA256 2358b7ced0474fd704db7f5fbf5fb2382babecf0b80049f6e4183ef3eb48d8d3 preview/fidelity/gpt-2/replies/drop-every-4th-block.jsonl
SHA256 ea08544f7d08a9b37e511efead065deeda21cf4dc9916dcf88341f2032bdf8a0 preview/fidelity/gpt-2/replies/smaller-model.jsonl
SHA256 8bcd5c26a47e202cb1c32426f4a4e7721765cb1ef6176a9579145d71b9d81a7d preview/zkvm-inference/slot-1/run.json
SHA256 70224a8768b089d38f7222d5de079328f7e976c5ed4e01e418769829262c84d5 preview/zkvm-inference/slot-2/run.json
SHA256 22112f126648b747aa851483c2b6350b0cfc4aa4c38a307bf8a486ce53f76b57 preview/zkvm-inference/slot-3/run.json
SHA256 52cc4faccaed28ed6c56660b86f07df9ade8d27a6a82282fcf26ed44a3c44054 preview/zkvm-inference/slot-1/manifest.json
SHA256 10ccf3ccd5e272a1d06b953f4bb55063172166abacab75358fe107e3b9ddf521 preview/zkvm-inference/slot-2/manifest.json
SHA256 520b1349a0553fbe85e615b4e43929c68d0cbaa3ad2e82e8c8a263656a03007c preview/zkvm-inference/slot-3/manifest.json
SHA256 bd61e348490726b3418533c19a4a2539727fc6bcc0af05dd8905461aa9bb83a9 the prompts file
SHA256 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a out/gpt2-int.bin
ALPHA 0.05
EXACT_UP_TO 20
SLOTS 1
SHA256 c6e93df14bf133be9a5b76722ef5e29c08187005b045b3da2e247870cc338077 out/fidelity-gate/laptop.jsonl
SCORES laptop row intgpt2-greedy 302 56 36 4 0 512 512 512 31 512 54 0 25 512 512
SCORES sessions row claimed-outputs 302 56 36 4 0 512 512 512 31 512 54 0 25 512 512
SCORES reference-2 honest rerun 512 512 512 512 512 512 512 512 512 512 512 512 512 512 512
SCORES q8_0 honest quantize:Q8_0 3 12 8 8 2 512 3 1 1 5 0 0 11 1 4
SCORES q4_k_m honest quantize:Q4_K_M 1 1 1 3 3 512 1 0 1 1 5 0 2 0 12
SCORES q3_k_s damaged quantize:Q3_K_S 1 1 1 3 0 512 1 1 0 0 8 0 2 1 4
SCORES q2_k damaged quantize:Q2_K 0 4 1 3 0 512 0 0 3 0 1 0 2 0 0
SCORES drop-every-4th-block damaged drop_blocks 0 0 1 0 0 512 0 1 0 0 0 0 1 0 1
SCORES smaller-model damaged other_model 0 2 1 2 0 512 1 1 5 4 0 0 0 0 4
SAME 15 of 15
TIME 51.97
```

## The figures

`python3 -I model/fidelity_gate.py`, which reads this record; its arithmetic is this repository's, written from the
RFC's text (the script's opening comment). The means, p-values, thresholds, states and the petal's word are derived.

```text
The benchmark's fidelity check on its GPT-2 rung, 15 prompts, alpha 0.05; record: research/runs/fidelity-gate.md
Matched prefix (FI-3), measured; mean, derived:
  laptop                 row      intgpt2-greedy   mean  238.6667   302 56 36 4 0 512 512 512 31 512 54 0 25 512 512
  sessions               row      claimed-outputs  mean  238.6667   302 56 36 4 0 512 512 512 31 512 54 0 25 512 512
  reference-2            honest   rerun            mean  512.0000   512 512 512 512 512 512 512 512 512 512 512 512 512 512 512
  q8_0                   honest   quantize:Q8_0    mean   38.0667   3 12 8 8 2 512 3 1 1 5 0 0 11 1 4
  q4_k_m                 honest   quantize:Q4_K_M  mean   36.2000   1 1 1 3 3 512 1 0 1 1 5 0 2 0 12
  q3_k_s                 damaged  quantize:Q3_K_S  mean   35.6667   1 1 1 3 0 512 1 1 0 0 8 0 2 1 4
  q2_k                   damaged  quantize:Q2_K    mean   35.0667   0 4 1 3 0 512 0 0 3 0 1 0 2 0 0
  drop-every-4th-block   damaged  drop_blocks      mean   34.4000   0 0 1 0 0 512 0 1 0 0 0 0 1 0 1
  smaller-model          damaged  other_model      mean   35.4667   0 2 1 2 0 512 1 1 5 4 0 0 0 0 4
  this machine's replies equal the sessions' claimed outputs, token for token: 15 of 15
FI-5: each honest control above each damaged one (p, derived):
  reference-2  above q3_k_s                 p = 6.10352e-05 (1/16384)
  q8_0         above q3_k_s                 p = 0.0341797 (35/1024)
  q4_k_m       above q3_k_s                 p = 0.296875 (19/64)   not above
  reference-2  above q2_k                   p = 6.10352e-05 (1/16384)
  q8_0         above q2_k                   p = 0.00219727 (9/4096)
  q4_k_m       above q2_k                   p = 0.140625 (9/64)   not above
  reference-2  above drop-every-4th-block   p = 6.10352e-05 (1/16384)
  q8_0         above drop-every-4th-block   p = 0.000488281 (1/2048)
  q4_k_m       above drop-every-4th-block   p = 0.00390625 (1/256)
  reference-2  above smaller-model          p = 6.10352e-05 (1/16384)
  q8_0         above smaller-model          p = 0.0166016 (17/1024)
  q4_k_m       above smaller-model          p = 0.208984 (107/512)   not above
  the bar: drop-every-4th-block, mean 34.4000
Row laptop (this machine's replies): mean 238.6667
  FI-6: p above the bar 0.000244141 (1/4096), p below the bar 1: FIDELITY held
  T_green = 275.0333: p = 0.712891 (365/512), not shown above
  T_upper = 37.1333: p = 0.000488281 (1/2048), shown above
  the petal: Mostly met (FM-6; decoding policy exact match; SLOTS 1)
Row sessions (the sessions' claimed outputs): mean 238.6667
  FI-6: p above the bar 0.000244141 (1/4096), p below the bar 1: FIDELITY held
  T_green = 275.0333: p = 0.712891 (365/512), not shown above
  T_upper = 37.1333: p = 0.000488281 (1/2048), shown above
  the petal: Mostly met (FM-6; decoding policy exact match; SLOTS 1)
```

The bar is the damaged control with the lowest mean of the four: `q4_k_m` does not score above `q3_k_s`, `q2_k` or
`smaller-model` (p = 0.30, 0.14 and 0.21), so only the copy with every fourth block dropped is below every honest
control. The row's two zeros (prompts 4 and 11) are replies whose first token is not the reference's: the integer
model's top token differs there from that of the 32-bit model in `llama.cpp`. Six replies match the reference in
full.

## What the benchmark published

Its own figures for the row of the three sessions, from its public repository at commit `bf33f043` (4 Dec 2026,
16:10 UTC): the site's data files `web/app/data/view.json` (SHA-256 `7b9fb6b9…d157`; the GPT-2 rung is
`rungs[2]`, the row `rows[0]`) and `web/app/data/prover.json` (SHA-256 `4f310e20…b76f`; the petal is
`zkvm-inference.criteria.rows[2]`), and the message of commit `fefaa368` (4 Dec 2026, 14:30 UTC), which added the
GPT-2 rung's fidelity run. Asserted: copied, not reproduced, except as `model/fidelity_gate.py --check` sets each one
beside its own.

| Figure | Value | Where |
|---|---|---|
| mean of reference-2 | `512.0` | `view.json`, `fidelity.controls[0].mean_prefix` |
| mean of q8_0 | `38.06666666666667` | `view.json`, `fidelity.controls[1].mean_prefix` |
| mean of q4_k_m | `36.2` | `view.json`, `fidelity.controls[2].mean_prefix` |
| mean of q3_k_s | `35.666666666666664` | `view.json`, `fidelity.controls[3].mean_prefix` |
| mean of q2_k | `35.06666666666667` | `view.json`, `fidelity.controls[4].mean_prefix` |
| mean of drop-every-4th-block | `34.4` | `view.json`, `fidelity.controls[5].mean_prefix` |
| mean of smaller-model | `35.46666666666667` | `view.json`, `fidelity.controls[6].mean_prefix` |
| bar | `drop-every-4th-block` | `view.json`, `fidelity.bar.control` |
| mean of the bar | `34.4` | `view.json`, `fidelity.bar.mean_prefix` |
| prompts | `15` | `view.json`, `rows[0].fidelity.n` |
| mean of the row | `238.66666666666666` | `view.json`, `rows[0].fidelity.mean_prefix` |
| p above the bar | `0.000244140625` | `view.json`, `rows[0].fidelity.p_above_bar` |
| p below the bar | `1.0` | `view.json`, `rows[0].fidelity.p_below_bar` |
| FIDELITY | `held` | `view.json`, `rows[0].checks[5].state` |
| T_upper | `37.1` | `prover.json`, the petal's text: "Above T_upper, 37.1 (Mostly met): shown." |
| above T_upper | `shown` | the same sentence |
| p above T_upper | `0.00049` | commit `fefaa368`'s message: "above the upper step (37.1, p = 0.00049)" |
| T_green | `275.0` | `prover.json`, the petal's text: "Above T_green, 275.0 (Met): not shown." |
| above T_green | `not shown` | the same sentence |
| p above T_green | `0.71` | commit `fefaa368`'s message: "not above the green step (275.0, p = 0.71)" |
| the petal | `Mostly met` | `prover.json`, `for_grade` |
| decoding policy of the claim | `exact match` | `prover.json`, the petal's text: "Decoding: exact match (only the model's top token)." |

## What this shows and what it does not

- **Shown:** on the benchmark's 15 prompts of its GPT-2 rung, the integer GPT-2 124M's greedy replies hold the
  benchmark's fidelity check, and the benchmark's grade of them is "Mostly met"; the same replies were proved on the
  benchmark's H200 on 4 Dec 2026 with this repository's first design, whose sessions the benchmark ran (its adapter
  at `bf33f043` pins this repository at `b428baf`). A stranger can reproduce the row without a GPU: the integer
  model's replies are the same on the laptop as on that machine.
- **The replies are the integer model's, whichever prover proves them.** Build B proves the same integer model of
  [`SPEC-0003`](../../specs/SPEC-0003-integer-gpt2.md); the benchmark has not run a session of build B, and this
  record says nothing of one.
- **Not shown:** fidelity on any other text, or with more prompts than 15. The gate is relative: its bar and its
  thresholds are the means of the benchmark's controls on those prompts, as the benchmark ran them. The words
  "Met", "Mostly met" and "Partly met" are the benchmark's grades, and the benchmark's own page is the one that
  counts for its board.
- **Not "Met":** `T_green` asks for a mean shown above 275.0, the midpoint between a second run of the reference
  (512 on every prompt) and its 8-bit copy (38.1); the row's 238.7 is below it.
- **Not measured here:** the benchmark's other fidelity figures, which are not part of the gate: the KL divergence
  of FI-7, which needs a weights file that `llama.cpp` loads, and the teacher-forced agreement of FI-10.
- **Another measure than the README's.** The 98.13 % of the README is top-token agreement with this repository's
  float reference, with teacher forcing, on this repository's own prompts.

## Gemma 3 270M

Not measured. The benchmark's level file at `bf33f043` has three rungs, Llama 4 Maverick, Llama 3.1 8B and GPT-2,
and none for Gemma 3 270M: there are no prompts, reference replies, controls or bar for it, and the check cannot be
applied without them. Making them would be defining a rung of the benchmark, which is the benchmark's to do. Gemma 3
270M is Google's model, released under the Gemma Terms of Use (https://ai.google.dev/gemma/terms); whoever runs
`scripts/m10-setup.sh` is bound by them.

## Reproduce

```sh
scripts/m1-setup.sh                      # the integer weights file out/gpt2-int.bin
cargo build --release                    # target/release/intgpt2
# FILE: the benchmark's prompts of its GPT-2 rung, made in a checkout of the benchmark at bf33f043 with
#   iproofs level prompts gpt-2 --out DIR     (FILE is DIR/prompts.jsonl)
python3 -I scripts/fidelity-gate.py --prompts FILE --fetch
python3 -I model/fidelity_gate.py --check
```

The first command downloads GPT-2 124M; the third downloads the benchmark's files into `attachments/raw/`, which
git ignores, and writes the replies to `out/fidelity-gate/`. The script stops if a file is not the one recorded here.
