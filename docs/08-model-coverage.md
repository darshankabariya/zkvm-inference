# 08. Which models build B's prover could serve: a study of the 200 most-downloaded

Stage 1 of the roadmap, 11 Dec 2026. Of the 200 most-downloaded text-generation repositories of the Hugging Face Hub
(30 days to 10 Dec 2026), half are dense transformers. Thirteen operations, eight of which GPT-2 124M already has, cover
84.5 % of those dense repositories and 57.3 % of all the downloads. Experts and latent attention ("v2") would add 5.5 %
of the repositories. The 42.5 % left are out of reach: most of them interleave attention with linear attention, a
state-space layer or a convolution. These are counts of configs, not of proofs. No operation beyond GPT-2's was built
when this study was made (section 6); Gemma 3 270M's and Llama 3.2 1B's were built since, as modules of the library
(`07-stage4-build-b.md`, section 15).

- **Library v1**, the operations of the prover's next release: embedding, learned positions, LayerNorm, RMSNorm,
  linear layer, rotation, attention, sliding window, query and key norms, activation table, gated MLP, residual, logits
  head. GPT-2 124M, Gemma 3 270M, Llama 3.2 1B and Llama 3.1 8B together need exactly these 13 (section 4).
- **v2** adds a router with its top-k, the experts and shared experts, and latent attention. It covers 11 of the 18
  repositories of experts.
- **Out of reach**, by the first reason of each: linear attention 61; sparse attention chosen by an indexer 10;
  state-space (Mamba) 7; short convolution 6; encoder-decoder 1 (section 2).

Gemma 3 270M, named here, is Google's model, released under the Gemma Terms of Use
(https://ai.google.dev/gemma/terms); whoever runs `scripts/m10-setup.sh` is bound by them. Llama 3.2 1B and Llama 3.1
8B, named here, are Meta's models, released under Meta's Llama 3.2 and Llama 3.1 Community License Agreements;
whoever runs `scripts/m30-setup.sh` is bound by them. Nothing of any model studied here is in this repository: only
what its public `config.json` says, at a commit.

## 1. What was counted

| | |
|---|---|
| The list | the Hub's API, `https://huggingface.co/api/models?pipeline_tag=text-generation&sort=downloads&direction=-1&limit=300`, fetched on 10 Dec 2026 at 18:44 UTC. The Hub gives `downloads` as the downloads of the last 30 days. The downloads are the Hub's figures (asserted); every count and share below is derived from them and from the configs by `python3 -I model/coverage.py` |
| The configs | each repository's `config.json` at the head of its `main`, at the commit the record gives. Read through another repository, by rule 2 of the script, where the repository has none: GGUF files read through the repository of the same name, Meta's gated configs through the ungated copies under `unsloth/` (the token of this laptop gets HTTP 403 on Meta's), a quantised copy through its base. No weights were fetched |
| What a config does not say | taken from the architecture's code in Hugging Face Transformers, commit `8a5c7dd` (main, 10 Dec 2026): that Qwen3 and Gemma 3 normalise queries and keys, that Qwen2 adds biases to queries, keys and values, that Gemma's norm multiplies by 1 + w, its embedding by sqrt(d), its sandwich norms, BLOOM's ALiBi, gpt-oss's attention sinks. An architecture whose code is not there (its repository's own) is classified from its config alone and marked so: an unknown norm or MLP counts as not covered |
| The study | the first 200 repositories of the list, after the test fixtures (rule 1); fine-tunes and quantised copies count under their base architecture, as separate repositories |
| The record | `../research/evidence/model-coverage-2026-12-11.md`, one row a repository (all 300, and the four models of stage 2), written by `python3 -I model/coverage.py --record RAW` from what `../research/evidence/scripts/coverage_fetch.py` fetched into RAW |

To check: `python3 -I model/coverage.py` prints everything below from the record; `--check` fails when this page no
longer quotes it. To do it again on a later list: the fetch script (it needs a network; a token only for gated
configs), then `--record`.

```
the study: the first 200 repositories of the list, by 30-day downloads, after the test fixtures and the repositories with no architecture to read (rule 1 and 2): 5 of the list's first 205 were left out (5 fixtures, 0 with none); 287430211 downloads in all
```

## 2. The classes

```
class dense: 97 of 200 repositories (48.5 %), 61.2 % of the downloads
class experts (v2): 18 of 200 repositories (9.0 %), 8.2 % of the downloads
class out of reach: 85 of 200 repositories (42.5 %), 30.6 % of the downloads
out of reach, by the first reason: linear attention 61; sparse attention chosen by an indexer 10; state-space (Mamba) 7; short convolution 6; encoder-decoder 1
out of reach, not attention: linear attention: 61
out of reach, not attention: state-space (Mamba): 7
out of reach, not attention: short convolution: 6
out of reach, far: sparse attention chosen by an indexer: 5
out of reach, far: sparse attention chosen by an indexer+hyper-connections+compressed attention: 4
out of reach, far: sparse attention chosen by an indexer+hyper-connections+n-gram embedding tables+compressed attention: 1
out of reach, encoder-decoder: 1
```

- **Dense:** a decoder whose every layer is attention and an MLP. Its operations are those of section 4, or a few
  others.
- **Experts (v2):** a decoder whose MLP is chosen per token among experts by a router.
- **Out of reach:** a layer that is not attention (linear attention as in Qwen3.5's `Qwen3_5GatedDeltaNet`, a
  state-space layer as in `NemotronHMamba2Mixer`, a short convolution), or sparse attention whose keys an indexer
  chooses, hyper-connections, n-gram embedding tables, compressed attention or looped layers, or an encoder-decoder.
  Build B proves relations of one position at a time, products and lookups; a recurrence over positions or a
  selection of the top keys is a different proof, not studied here.

## 3. The table

One row an architecture, as the configs of its repositories in the study give it; "(config only)" where its code was
not read; a value with a count in brackets where the repositories differ.

| architecture | repositories | downloads | class | norm | eps | activation | MLP | heads | key-value heads | head size | bias | positions | window | QK norms | soft caps | embedding | vocabulary | experts | other | not attention / far |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| qwen2 | 30 | 10.8 % | v1 | RMSNorm | 1e-06 (29); 1e-05 (1) | SiLU | gated | 12 to 40 | 2 to 8 | 64 to 128 | qkv | rot default | - | - | - | untied (20); tied (10) | 151936 to 152064 | - | - | - |
| qwen3_5 | 26 | 8.9 % | out of reach | RMSNorm | 1e-06 | SiLU | gated | 8 to 24 | 2 to 4 | 256 | - | rot default mrope partial 0.25 | - | - | - | untied (24); tied (2) | 248320 | - | attention output gate | linear attention |
| qwen3 | 23 | 24.4 % | v1 | RMSNorm | 1e-06 | SiLU | gated | 16 to 64 | 8 | 128 | - | rot default (22); rot yarn (1) | - (22); 2048 in 5 of 5 (1) | yes | - | tied (12); untied (11) | 151936 to 248320 | - | - | - |
| qwen3_5_moe (config only) | 21 | 6.7 % | out of reach | RMSNorm | 1e-06 | SiLU | ? | 16 to 32 | 2 | 256 | - | rot default mrope partial 0.25 | - | - | - | untied | 248320 | 256, top 8, softmax, shared 1 (17); 512, top 10, softmax, shared 1 (4) | attention output gate | linear attention |
| llama | 17 | 6.7 % | v1 | RMSNorm | 1e-05 (12); 1e-06 (3) | SiLU | gated | 9 to 64 | 2 to 8 | 64 to 128 | - | rot default (10); rot llama3 (7) | - | - | - | untied (12); tied (5) | 32000 to 130560 | - | - | - |
| nemotron_h | 7 | 1.4 % | out of reach | RMSNorm | 1e-05 | ReLU squared | ? | 32 to 64 | 2 | 128 | - | rot default | - | - | - | untied | 131072 | 128, top 6, softmax, shared 1 (4); 512, top 22, softmax, shared 1 (3) | - | state-space (Mamba) |
| qwen3_moe | 6 | 2.5 % | v2 | RMSNorm | 1e-06 | SiLU | gated | 32 | 4 | 128 | - | rot default | - | yes | - | untied | 151936 | 128, top 8, softmax, shared 0 | - | - |
| gemma4 | 6 | 2.0 % | dense, beyond v1 4; experts, beyond v2 2 | RMSNorm | 1e-06 | GELU tanh | gated | 8 to 32 | 2 to 16 | 256 | - | rot default/proportional (per layer kind) partial 0.25/1.0 (5); rot default (1) | 512 in 35 of 42 (2); 1024 in 25 of 30 (2); - (1) ... | yes | logits 30 (5); - (1) | tied sqrt(d) | 262144 | - (4); 128, top 8, softmax, shared 0 (2) | norms on values; norms after attention and MLP; keys equal values; other head size in global layers; proportional rotation (3); norms on values; norms after attention and MLP; per-layer input embeddings; keys and values shared across layers; other head size in global layers; proportional rotation (2); norms on values; norms after attention and MLP (1) | - |
| gpt_oss | 5 | 3.2 % | experts, beyond v2 | RMSNorm | 1e-05 | SiLU | gated | 64 | 8 | 64 | qkv | rot yarn | 128 in 12 of 24 (3); 128 in 18 of 36 (2) | - | - | untied | 201088 | 32, top 4, softmax, shared 0 (3); 128, top 4, softmax, shared 0 (2) | attention sinks; clamped SwiGLU | - |
| gpt2 | 4 | 12.2 % | v1 | LayerNorm | 1e-05 | GELU tanh | plain | 8 to 20 | 8 to 20 | 64 | qkv | learned | - | - | - | tied | 50257 | - | - | - |
| glm_moe_dsa (config only) | 4 | 1.4 % | out of reach | RMSNorm | 1e-05 | SiLU | ? | 64 | 64 | 256 | - | rot default | - | - | - | untied | 154880 | 256, top 8, sigmoid, shared 1 | latent attention | sparse attention chosen by an indexer |
| deepseek_v3 | 4 | 1.3 % | v2 | RMSNorm | 1e-06 (3); 1e-05 (1) | SiLU | gated | 64 to 128 | 64 to 128 | 192 | - | rot yarn | - | - | - | untied | 129280 to 163840 | 256, top 8, sigmoid, shared 1 (3); 384, top 8, sigmoid, shared 1 (1) | latent attention | - |
| spark2_5 (config only) | 4 | 1.1 % | dense, beyond v1 | RMSNorm | 1e-06 | GELU | ? | 16 | 4 | 256 | - | rot default (per layer kind) partial 0.25/1.0 | 512 in 27 of 36 | - | - | tied | 131072 | - | attention output gate | - |
| qwen4_exp (config only) | 4 | 1.1 % | out of reach | RMSNorm | 1e-06 | SiLU | ? | 24 | 2 | 256 | - | rot default mrope partial 0.25 | - | - | - | untied | 248320 | 512, top 10, softmax, shared 1 | attention output gate | linear attention; sparse attention chosen by an indexer+hyper-connections+n-gram embedding tables |
| deepseek_v4 (config only) | 4 | 0.8 % | out of reach | RMSNorm | 1e-06 | SiLU | ? | 64 | 1 | 512 | - | rot yarn | 128 in all | - | - | untied | 129280 | 256, top 6, sqrtsoftplus, shared 1 | latent attention; clamped SwiGLU | sparse attention chosen by an indexer+hyper-connections+compressed attention |
| qwen3_next (config only) | 4 | 0.7 % | out of reach | RMSNorm | 1e-06 | SiLU | ? | 16 | 2 | 256 | - | rot default partial 0.25 | - | - | - | untied | 151936 | 512, top 10, softmax, shared 1 | - | linear attention |
| lfm2_moe (config only) | 3 | 1.1 % | out of reach | ? | 1e-05 | ? | ? | 32 | 8 | 64 | - | rot default | - | - | - | tied | 128000 | 64, top 4, softmax, shared 0 | - | short convolution |
| qwen4_moe (config only) | 3 | 0.8 % | out of reach | RMSNorm | 1e-06 | SiLU | ? | 16 | 2 | 256 | - | rot default mrope partial 0.25 | - | - | - | untied | 248320 | 256, top 8, softmax, shared 1 | attention output gate | linear attention; sparse attention chosen by an indexer+hyper-connections+n-gram embedding tables |
| gpt_neox | 3 | 0.6 % | v1 | LayerNorm | 1e-05 | GELU | plain | 8 to 12 | 8 to 12 | 64 | qkv | rot default partial 0.25 (2); rot default (1) | - | - | - | untied | 44416 to 50304 | - | parallel attention and MLP (2); - (1) | - |
| glm5_next (config only) | 2 | 1.1 % | out of reach | RMSNorm | 1e-05 | SiLU | ? | 64 | 64 | 256 | - | ? | - | - | - | untied | 154880 | 288, top 8, sigmoid, shared 1 | latent attention; clamped SwiGLU | linear attention; sparse attention chosen by an indexer+hyper-connections |
| mistral | 2 | 0.4 % | v1 | RMSNorm | 1e-05 | SiLU | gated | 32 | 8 | 128 | - | rot default | - | - | - | untied | 32000 to 32768 | - | - | - |
| gemma2 | 2 | 0.4 % | dense, beyond v1 | RMSNorm 1+w | 1e-06 | GELU tanh | gated | 16 | 8 | 256 | - | rot default | 4096 in half | - | scores 50, logits 30 | tied sqrt(d) | 256000 | - | norms after attention and MLP | - |
| bloom | 2 | 0.4 % | dense, beyond v1 | LayerNorm | 1e-05 | GELU tanh | plain | 16 | 16 | 64 | qkv | alibi | - | - | - | tied | 250880 | - | embedding LayerNorm | - |
| deepseek_v32 (config only) | 1 | 5.0 % | out of reach | RMSNorm | 1e-06 | SiLU | ? | 128 | 128 | 192 | - | rot yarn | - | - | - | untied | 129280 | 256, top 8, sigmoid, shared 1 | latent attention | sparse attention chosen by an indexer |
| opt | 1 | 1.9 % | v1 | LayerNorm | 1e-05 | ReLU | plain | 12 | 12 | 64 | qkv | learned | - | - | - | tied | 50272 | - | - | - |
| deepseek_v41 (config only) | 1 | 0.7 % | out of reach | RMSNorm | 1e-20 | SiLU | ? | 64 | 1 | 512 | - | rot yarn | 128 in all | - | - | untied | 129280 | 384, top 6, sqrtsoftplus, shared 1 | latent attention; clamped SwiGLU | sparse attention chosen by an indexer+hyper-connections+n-gram embedding tables+compressed attention |
| k2_horizon (config only) | 1 | 0.5 % | dense, beyond v1 | RMSNorm | 1e-06 | SiLU | ? | 32 | 8 | 128 | - | rot default | - | - | - | untied | 250624 | - | - | - |
| glm4_moe_lite | 1 | 0.3 % | v2 | RMSNorm | 1e-05 | SiLU | gated | 20 | 20 | 256 | - | rot default | - | - | - | untied | 154880 | 64, top 4, softmax, shared 1 | latent attention | - |
| minicpm_sala (config only) | 1 | 0.2 % | out of reach | RMSNorm | 1e-06 | SiLU | ? | 32 | 2 | 128 | - | rot default | - | yes | - | untied x 12 | 73448 | - | attention output gate | linear attention |
| gemma4_unified (config only) | 1 | 0.2 % | dense, beyond v1 | RMSNorm | 1e-06 | GELU tanh | ? | 16 | 8 | 256 | - | rot default/proportional (per layer kind) partial 0.25/1.0 | 1024 in 40 of 48 | - | logits 30 | tied | 262144 | - | keys equal values; other head size in global layers; proportional rotation | - |
| lfm2 (config only) | 1 | 0.2 % | out of reach | ? | 1e-05 | ? | gated | 32 | 8 | 64 | - | rot default | - | - | - | tied | 65536 | - | - | short convolution |
| granite | 1 | 0.2 % | v1 | RMSNorm | 1e-05 | SiLU | gated | 32 | 8 | 128 | - | rot default | - | - | - | tied x 12 | 100352 | - | - | - |
| inkling2_loop (config only) | 1 | 0.1 % | out of reach | RMSNorm | 1e-06 | ? | ? | 24 | 8 | 128 | - | ? | 1024 in all | - | logits 30 | ? | 201024 | 128, top 8, softmax, shared 0 | - | short convolution; looped layers |
| t5gemma (config only) | 1 | 0.1 % | out of reach | ? | ? | ? | ? | ? | ? | ? | - | ? | - | - | - | ? | ? | - | - | - |
| lfm3 (config only) | 1 | 0.1 % | out of reach | ? | 1e-05 | ? | ? | 16 | 4 | 128 | - | rot default (per layer kind) partial 0.5/1.0 | 256 in 5 of 11 | - | - | tied | 128000 | - | norms after attention and MLP | short convolution |
| exaone (config only) | 1 | 0.1 % | dense, beyond v1 | ? | 1e-05 | SiLU | ? | 32 | 8 | 128 | - | rot llama3 | - | - | - | untied | 102400 | - | - | - |
| qwen2_5_vl | 1 | 0.1 % | v1 | RMSNorm | 1e-06 | SiLU | gated | 28 | 4 | 128 | qkv | rot default mrope | - | - | - | untied | 152064 | - | - | - |

## 4. Library v1

The operations the four models need, from their own configs (the record's last table):

| Model | Its operations |
|---|---|

| GPT-2 124M | LayerNorm, activation table, attention, embedding, head, learned positions, linear, residual |
| Gemma 3 270M | RMSNorm, activation table, attention, embedding, gated MLP, head, linear, query and key norms, residual, rotation, sliding window |
| Llama 3.2 1B | RMSNorm, activation table, attention, embedding, gated MLP, head, linear, residual, rotation |
| Llama 3.1 8B | RMSNorm, activation table, attention, embedding, gated MLP, head, linear, residual, rotation |

Then the rule of the script: add the operation that brings in the most dense repositories, while it brings in at least
3. None does: ALiBi (BLOOM) and soft caps (Gemma 2) bring in 2 each. So v1 is the four models' operations:

```
library v1 (13 operations): LayerNorm, RMSNorm, activation table, attention, embedding, gated MLP, head, learned positions, linear, query and key norms, residual, rotation, sliding window
library v1 covers 82 of the 97 dense repositories (84.5 %), 82 of the 200 in the study (41.0 %); by downloads 93.5 % of the dense, 57.3 % of all
dense repositories left out by v1, by the operation they need beyond it: code not read 7; soft caps 6; wiring: other head size in global layers 4; wiring: norms on values 4; attention output gate 4; wiring: keys and values shared across layers 2; wiring: per-layer input embeddings 2; ALiBi 2; wiring: keys equal values 2
```

As modules, the 13 are 11, two being options of others: query and key norms are RMSNorm on each head, and the sliding
window is a mask of attention. What each needs:

| Module | Built for GPT-2 | What v1 adds to it | For |
|---|---|---|---|
| embedding | yes, tied, with learned positions | an untied embedding; a constant scale, folded into the multipliers | Llama 3.1 8B (untied), Gemma (sqrt(d)) |
| LayerNorm | yes | the gain 1 + w, folded into the gain | |
| RMSNorm | no | RMSNorm on a row and on each head | Gemma 3, Llama, Qwen |
| linear layer | yes, with bias | without bias | most |
| rotation | no | pairs turned by a table of the position, any rule of frequencies (default, Llama 3, YaRN, partial, a base per kind of layer) | all but GPT-2 |
| attention | yes, every head its keys | grouped keys and values; a sliding window in some layers | Gemma 3, Llama, Qwen |
| activation table | yes, GPT-2's GELU (its tanh form) | SiLU, the exact GELU and ReLU: the same lookup, another table | Llama, Qwen (SiLU) |
| gated MLP | no | the product of the activation of one half with the other half | Gemma 3, Llama, Qwen |
| residual, logits head | yes | | |

A rule of frequencies changes the table, not the operation: the converter writes the cosines and sines of each
position, and the prover reads them as weights, as GPT-2's GELU table is read. Gemma 3 270M's integer forward pass is
specified in `../specs/SPEC-0004-integer-gemma3.md` (a draft), and Llama 3's, since this study, in
`../specs/SPEC-0005-integer-llama3.md` (a draft).

## 5. v2 and what is out of reach

```
v2 (experts: a router, its top-k, the experts and shared experts; latent attention) adds 11 of the 18 expert repositories (5.5 % of the study, 4.1 % of the downloads): v1 and v2 cover 93 of 200 (46.5 %), 61.4 % of the downloads
expert repositories left out by v2, by what they need beyond it: attention sinks 5; clamped SwiGLU 5; soft caps 2; wiring: other head size in global layers 2; wiring: keys equal values 2; wiring: norms on values 2
```

- v2 holds Qwen3's experts (`qwen3_moe`), DeepSeek V3 and its fine-tunes and copies (latent attention and experts,
  Kimi K2 among them) and GLM-4.7-Flash. gpt-oss needs attention sinks and a clamped SwiGLU besides; Gemma 4's
  experts, Gemma 4's other wiring.
- Most of the out of reach are one family: Qwen3.5 and its fine-tunes and copies (`qwen3_5`, 26 repositories, and
  `qwen3_5_moe`, 21), in which three of every four layers are linear attention (`full_attention_interval` 4).

## 6. What this does not show

- **Downloads are not use.** A repository's downloads count file fetches over 30 days, by the Hub's own rules;
  automated tests fetch some models many times (`trl-internal-testing/tiny-Qwen3ForCausalLM`, a test fixture left out
  by rule 1, had 1,843,029). The list changes from week to week; this one is of 10 Dec 2026.
- **A config is not the code.** Where a trait is in the code and not in the config, it is read in Transformers at one
  commit for the architectures marked so, and assumed the same for every repository of that architecture; a
  repository with code of its own (`auto_map`) may differ. Nothing was run.
- **Covered is not proved.** "v1 covers" means each of the model's operations is one of v1's. When this study was
  made no operation beyond GPT-2's was built, specified for Llama or measured (Gemma 3 270M's and Llama 3.2 1B's were
  since, `07-stage4-build-b.md`, section 15); a model's proving time grows with its size and is not estimated here.
- **Integer forward passes differ.** Each model needs its own integer forward pass and converter (as `SPEC-0003` and
  `SPEC-0004` are for GPT-2 124M and Gemma 3 270M) and its own fidelity measure; v1's operations are the arithmetic,
  not that.

