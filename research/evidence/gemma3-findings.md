# Gemma 3 270M: what its files say

Written 26 Nov 2026, at milestone M10 of `plan/BUILD-PLAN.md` (a second architecture). The plan's table of
this model's design was asserted from memory. This file replaces each assertion by what the model's own
files say, with where it was read; `specs/SPEC-0004-integer-gemma3.md` is written from this file and from
the code named in section G5.

Grades as in `README.md`. *Measured* here: a size or hash that a command of this repository computed over a
file it holds. *Asserted*: what a page or a file of someone else says and this repository did not reproduce.

## G1. Where the files come from

**The model.** Gemma 3 270M, the pretrained text model, is Google's: `google/gemma-3-270m` on Hugging
Face, at revision `9b0cfec892e2bc2afd938c98eabe4e4a7b1e0ca1` (its only revision on 26 Nov 2026, last changed
14 Aug 2025 as the hub reports). Its files are behind a form ("gated", in the hub's word `manual`). The list
of its files with their sizes and hashes is public all the same: the hub's API gives it to a request
without a token (`scripts/m10-setup.sh`, step 3).

| File of `google/gemma-3-270m` | Bytes | What Hugging Face publishes for it (asserted by the hub) |
|---|---|---|
| `model.safetensors` | 536,223,056 | SHA-256 `abb58eb73aece5163624090d5383c59cbcdb9e9539ec84cb864f74386c4b21d5` |
| `tokenizer.model` | 4,689,074 | SHA-256 `1299c11d7cf632ef3b4e11937501358ada021bbdf7c47638d13c0ee982f2e79c` |
| `tokenizer.json` | 33,384,570 | SHA-256 `7d4046bf0505a327dd5a0abbb427ecd4fc82f99c2ceaa170bc61ecde12809b0c` |
| `config.json` | 1,352 | git blob id `48bf8ed00bfb682ff0d4713914e9934c85caae4f` |
| `tokenizer_config.json` | 1,155,375 | git blob id `550423832ceb5344d2910f2a099d79da8e850686` |
| `added_tokens.json` | 35 | git blob id `e17bde03d42feda32d1abfca6d3b598b9a020df7` |
| `special_tokens_map.json` | 662 | git blob id `1a6193244714d3d78be48666cb02cdbfac62ad86` |
| `generation_config.json`, `README.md` | 133; 28,276 | not used |

The hub publishes a SHA-256 for the files it stores as large files and a git blob id for the others. A git
blob id is the SHA-1 of the word `blob`, the length of the file and its bytes, so it names the bytes as a
SHA-256 does.

**The files this repository uses.** When milestone M10 ran, the form of the gated repository had not
yet given the project access. As decided on 26 Nov 2026 (`plan/DECISIONS.md`, D-015), the files were taken from a copy
that has no form, `unsloth/gemma-3-270m` at revision `edcf1fe394ee1168e7c5538afd104cfb1f7947e6`, and each was
held to what the hub publishes for Google's repository. `scripts/m10-setup.sh` downloads them, without a
token, into the ignored `attachments/raw/gemma3/` and stops on any size or hash that is not the one below.

| File of the copy | Bytes | SHA-256 (measured) | Google's bytes? | Used for |
|---|---|---|---|---|
| `model.safetensors` | 536,223,056 | `abb58eb7...21d5`, the published one | **yes** | the weights: converter, float reference, serving |
| `tokenizer.model` | 4,689,074 | `1299c11d...e79c`, the published one | **yes** | the token ids of the tracked texts |
| `added_tokens.json` | 35 | `50b2f405...a946` | yes: the published git blob id | read by the float reference's tokenizer loader |
| `special_tokens_map.json` | 662 | `2f7b0adf...a397` | yes: the published git blob id | the same |
| `config.json` | 1,372 | `7944b2cf...ad82` | no | Google's file is made from it again, see below |
| `tokenizer.json` | 33,384,568 | `4667f208...d795` | no | the float reference and serving; held to the ids of `tokenizer.model` (G4) |
| `tokenizer_config.json` | 1,155,346 | `1233befa...0f76` | no | the same |

The SHA-256 in full are in `scripts/m10-setup.sh`.

**Google's `config.json`, made again.** The copy's `config.json` is 20 bytes longer than Google's. Without its
line `"unsloth_fixed": true,` and with `"transformers_version": "4.55.0.dev0"` in place of `"4.55.2"`, it is a
file of 1,352 bytes whose git blob id is `48bf8ed00bfb682ff0d4713914e9934c85caae4f`, the one the hub
publishes for Google's `config.json`, and whose SHA-256 is
`8983343e5bfbf8e336d222a522a1d781443491e9de2d081b8856f8fd26ab6046` (measured; `scripts/m10-setup.sh`, step 4).
So every value in section G3 is a value of Google's own file, byte for byte, and not of the copy. The
float reference and the converter read that file (`attachments/raw/gemma3/ref/config.json`).

## G2. Sizes: the shapes of the tensors

`model.safetensors` holds 236 tensors, all bfloat16, with 268,098,176 parameters in all (measured: the
file's header, which lists every tensor with its type and shape; the converter refuses a file whose shapes
contradict `config.json`).

| Tensor | Shape | Count | What it gives |
|---|---|---|---|
| `model.embed_tokens.weight` | 262,144 x 640 | 1 | vocabulary `V` = 262,144, width `d` = 640; there is no separate head matrix: the head is tied to it |
| `model.layers.N.self_attn.q_proj.weight` | 1,024 x 640 | 18 | 18 blocks; `H` = 4 query heads of `d_head` = 256 |
| `...self_attn.k_proj.weight`, `v_proj.weight` | 256 x 640 | 18 each | `G` = 1 key-value head |
| `...self_attn.o_proj.weight` | 640 x 1,024 | 18 | the attention output, 1,024 wide, back to 640 |
| `...self_attn.q_norm.weight`, `k_norm.weight` | 256 | 18 each | a norm on queries and on keys, one gain vector for all heads |
| `...mlp.gate_proj.weight`, `up_proj.weight` | 2,048 x 640 | 18 each | `F` = 2,048; two matrices on the same input |
| `...mlp.down_proj.weight` | 640 x 2,048 | 18 | |
| `...input_layernorm`, `post_attention_layernorm`, `pre_feedforward_layernorm`, `post_feedforward_layernorm` `.weight` | 640 | 18 each | four norms in a block |
| `model.norm.weight` | 640 | 1 | a last norm |

No tensor is a bias, and no tensor is a table of positions.

## G3. What no tensor shows: `config.json`

Each value is a field of Google's `config.json` (G1). "Read in" names where `transformers` 5.24.0, the
float reference of this repository, uses the field; the file is `models/gemma3/modeling_gemma3.py` unless
another is named.

| Field | Value | What it means, and where that was read |
|---|---|---|
| `model_type`, `architectures` | `gemma3_text`, `Gemma3ForCausalLM` | the text model, with no vision part |
| `num_hidden_layers`, `hidden_size`, `head_dim`, `num_attention_heads`, `num_key_value_heads`, `intermediate_size`, `vocab_size` | 18, 640, 256, 4, 1, 2,048, 262,144 | as the shapes of G2 |
| `layer_types` | five times `sliding_attention`, then `full_attention`, three times over | blocks 5, 11 and 17 (counted from 0) look at every earlier position; the other 15 at a window. `Gemma3TextModel.forward` gives each block the mask of its type |
| `sliding_window` | 512 | a position looks at the last 512 positions, itself included: position `q` sees position `k` if `k <= q` and `k > q - 512` (`masking_utils.py`, `sliding_window_overlay` and `causal_mask_function`) |
| `rope_theta` | 1,000,000 | the base of the rotation in the blocks with full attention |
| `rope_local_base_freq` | 10,000 | the base in the blocks with a window. `transformers` 5.24.0 reads the two as `rope_parameters` per layer type (measured: the loaded configuration prints `sliding_attention` 10,000 and `full_attention` 1,000,000). The angle of position `t` and pair `i` is `t * base^(-2i / head_dim)`; entry `i` of the first half of a head is paired with entry `i` of the second half (`Gemma3RotaryEmbedding`, `rotate_half`, `apply_rotary_pos_emb`). Queries and keys are rotated, values are not |
| `query_pre_attn_scalar` | 256 | the product of a query and a key is multiplied by 256^-0.5 = 1/16 (`Gemma3Attention.scaling`, `eager_attention_forward`) |
| `rms_norm_eps` | 10^-6 | `Gemma3RMSNorm`: `x / sqrt(mean(x^2) + eps) * (1 + weight)`; no mean is subtracted and there is no bias |
| `hidden_activation` | `gelu_pytorch_tanh` | the tanh form of GELU, the formula of GPT-2's `gelu_new`. The hidden value is `gelu(gate_proj(x)) * up_proj(x)` (`Gemma3MLP`) |
| `attn_logit_softcapping`, `final_logit_softcapping` | null, null | nothing caps the attention logits or the logits |
| `attention_bias`, `use_bidirectional_attention` | false, false | no biases; attention looks backwards only |
| `bos_token_id`, `eos_token_id`, `pad_token_id` | 2, 1, 0 | the first token of a sequence is 2 (G4) |
| `max_position_embeddings` | 32,768 | the float model's limit; the integer weights file holds rotation tables for 1,024 positions |
| `torch_dtype` | `bfloat16` | the type of the stored weights |

Where the layers of a block are, as read in `Gemma3DecoderLayer.forward` and `Gemma3Attention.forward`:
norm, attention, **norm, then add**; norm, MLP, **norm, then add**. Queries and keys are normalised per
head before the rotation. The embedding is multiplied by `hidden_size^0.5` (`Gemma3TextScaledWordEmbedding`),
and the last norm comes before the head (`Gemma3TextModel.forward`).

**Against the plan's table** (`plan/BUILD-PLAN.md`, "Milestone M10", asserted from memory): every row
holds. Three things it did not say: the two norms of queries and keys have one gain vector each for all
heads of a block; the window counts the position itself, so it reaches 511 positions back; and
`added_tokens.json` names one more token, `<image_soft_token>` with id 262,144, which is outside the
embedding matrix and cannot be an input of this model.

## G4. The tokenizer

`tokenizer.model` is a SentencePiece file of 262,144 pieces whose own header gives the ids of the
beginning-of-sequence, end-of-sequence, padding and unknown tokens as 2, 1, 0 and 3 (measured, with
`sentencepiece` 0.2.3). The tracked token ids of this repository's texts
(`tests/prompts/gemma3.prompts.tokens.txt`, `convert/calibration/gemma3.calibration.tokens.txt`) are what
that file gives, with token 2 put first, as the float model's tokenizer does (`tokenizer.json`'s
post-processor, and `add_bos_token` in `tokenizer_config.json`).

The copy's `tokenizer.json` is not Google's file. It gives the same ids as `tokenizer.model` for each of
the 20 prompts and the 12 calibration texts, 1,059 and 743 tokens (measured; `scripts/m10-setup.sh`, step 5,
and `convert/tests_download/test_gemma3.py`). That is a comparison on 32 texts, not a proof that the two
tokenizers agree on every text. The float reference is fed token ids, so it does not tokenise.

## G5. The float reference

`transformers` 5.24.0 with PyTorch 2.15.0 on the laptop's CPU, `Gemma3ForCausalLM.from_pretrained` with
`dtype=torch.float32`: the stored bfloat16 weights widened to float32, which is exact, and float32
arithmetic from there (`convert/intgpt2/gemma3/floatref.py`). A comment in `transformers` says that a
bfloat16 model rounds the embedding's factor; in float32 it is the float32 nearest to the square root of 640.

The converter calibrates with its own float64 copy of the model (`convert/intgpt2/gemma3/floatmodel.py`),
written from the code named in G3. `convert/tests_download/test_gemma3.py` holds it to the float reference: on
three calibration texts, and on 600 tokens, longer than the window, its logits must be within 0.005 of the
reference's and give the same top token wherever the reference's lead is clear (the test's bounds; it passes,
`research/runs/M10-exit-test.md`, section 2). The same file compares the integer model itself with the float
reference by top token past the window.

## G6. Licence and terms

**What the files state.** The model card's metadata names the licence `gemma`, for Google's repository and
for the copy (asserted by the hub's API, read 26 Nov 2026). The terms are the **Gemma Terms of Use**,
https://ai.google.dev/gemma/terms, "Last modified: April 1, 2026", read 26 Nov 2026; their appendix lists
"Gemma 3". Use is further bound by the **Gemma Prohibited Use Policy**,
https://ai.google.dev/gemma/prohibited_use_policy, "Last modified: February 21, 2024". Copies of both pages
as fetched are in the ignored `attachments/raw/gemma-terms/`. What follows is a reading of those texts, not
legal advice.

Short quotations, each from the Gemma Terms of Use:

- Section 1.1(c): Gemma means the models and weights of the appendix "regardless of the source that you
  obtained it from". The terms are the same for a copy taken from another repository.
- Section 1.1(e): "Model Derivatives" are "all (i) modifications to Gemma, (ii) works based on Gemma, or
  (iii) any other machine learning model which is created by transfer of patterns of the weights,
  parameters, operations, or Output of Gemma"; and "For clarity, Outputs are not deemed Model Derivatives."
- Section 3.1: "You may reproduce or Distribute copies of Gemma or Model Derivatives if you meet all of the
  following conditions", which are four: the use restrictions of section 3.2 as "an enforceable provision
  in any agreement" that governs use or distribution, with notice of them to those one distributes to; "a
  copy of this Agreement" to all recipients; "prominent notices stating that you modified the files" on
  modified files; and, for distributions other than a hosted service, a "Notice" text file with the
  sentence "Gemma is provided under and subject to the Gemma Terms of Use found at
  gemma.ai/resources/terms".
- Section 3.2: no use "for the restricted uses set forth in the Gemma Prohibited Use Policy" or "in
  violation of applicable laws and regulations".
- Section 3.3: "Google claims no rights in Outputs you generate using Gemma."
- Section 4.2: nothing in the terms grants a right "to use Google's trademarks, trade names, logos or to
  otherwise suggest endorsement".

**What this asks of this repository.**

| | |
|---|---|
| What the repository distributes of Gemma | Nothing. No weights, no tokenizer file and no configuration file are tracked. The integer weights file `out/gemma3-int.bin` is a modification of Gemma's weights, so a Model Derivative under section 1.1(e), and is not tracked either; nor are the hints, which are results of its matrix products |
| What is tracked and was made with Gemma | Token ids of this repository's own texts; the greedy replies of the integer model (`tests/expected/`, `tests/requests/`), which are Outputs; and SHA-256 digests of the weights file and of logits. Under sections 1.1(e) and 3.3 Outputs are not Model Derivatives and Google claims no rights in them |
| What milestone M11 should add before the repository is public | A sentence wherever the model is named that it is Google's Gemma 3 270M, released under the Gemma Terms of Use, with the link, and that whoever runs `scripts/m10-setup.sh` downloads it and is bound by those terms and by the Prohibited Use Policy. No logo and no wording that suggests Google's endorsement (section 4.2) |
| If the repository ever distributed the integer weights file, or offered the model as a service | The four conditions of section 3.1 would apply: the use restrictions passed on as a binding provision with notice, a copy of the terms, a notice that the files were modified, and the "Notice" file with its sentence. The repository's own licence (D-013) cannot stand in for them |

**Not established.** Whether copying the model's files and the integer weights file to a rented machine for
the project's own run is a "Distribution" under section 1.1(b); it was treated as the project's own
use. (Corrected on 27 Nov 2026: this said "on one machine that was destroyed after the run". The machine that
held the files stood stopped with its disk for some hours, twice, before it was given back, and two other
machines were rented in between and given back with nothing run on them: `research/runs/M10-exit-test.md`,
"How part B went".) Whether a model commitment or a proof is a Model
Derivative; neither carries a weight. Whether the terms changed between the model's release and the
version read here.

## G7. Limits of this file

- The published hashes are the hub's statements about Google's repository. This repository checked its
  own files against them and made `config.json` again; it never held Google's repository itself.
- The reading of `transformers` is of release 5.24.0 as installed by `convert/uv.lock`. The integer model
  is not held to this reading but to that code running: `convert/tests_download/test_gemma3.py` and the
  fidelity report.
- Nothing here is about Gemma 3's larger models, which take images and have other sizes.
