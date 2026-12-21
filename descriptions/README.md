# Model descriptions

A model's description tells build B's prover and its guest which model a proof is about: its sizes, its integer
semantics, and which operation of the library each slot of the decoder uses. It is one text file a model, read by the
host (the commands of `tensor`), by the prover and by the guest, and made from the model's `config.json` where that
file says enough (`convert/intgpt2/describe.py`). Since milestone M28 (11 Dec 2026; `docs/07-stage4-build-b.md`,
section 15) there is one guest program for every model: the description is one of its inputs.

Its SHA-256 goes into the proof's transcript beside the weights' root `R`, and the guest commits it as its third public
value, after the claim and `C`. Whoever checks a proof compares that value with the SHA-256 of the description they
expect (`crates/tensor-model-verifier`, `--description`; GPT-2 124M's by default): it is the reader's duty, as the nine
sizes were before M28 (`specs/SPEC-0001-claim.md`, section 10). A reader who expects a model expects two things of it:
its `R`, which the claim carries, and its description, whose SHA-256 is the third public value.

## The files

| File | Model | `config.json` read from, at commit | Bytes | SHA-256 | Operations this build has no module for |
|---|---|---|---|---|---|
| `gpt2-124m.txt` | GPT-2 124M | `openai-community/gpt2`, `607a30d` | 729 | `0f71adab…e426` | none: this build proves it |
| `gemma-3-270m.txt` | Gemma 3 270M | `google/gemma-3-270m`, `9b0cfec` | 987 | `fee30044…80c7` | none since milestone M29: this build proves it, by the template of the rotated decoders |
| `llama-3.2-1b.txt` | Llama 3.2 1B | `meta-llama/Llama-3.2-1B`, `4e20de3` | 932 | `4bbb8c64…9866` | none since milestone M30: the template of the rotated decoders, in Llama 3's form |
| `llama-3.1-8b.txt` | Llama 3.1 8B | `meta-llama/Llama-3.1-8B`, `d04e592` | 935 | `236127e3…cf6d` | none since milestone M30: the template of the rotated decoders, in Llama 3's form |
| `llama-3.1-8b-instruct.txt` | Llama 3.1 8B Instruct | `unsloth/Llama-3.1-8B-Instruct`, `4699cc7` | 950 | `afb0b945…986d` | none since milestone M30: the template of the rotated decoders, in Llama 3's form |

Each file's comments give the full commit of its source; `shasum -a 256 descriptions/*.txt` gives the full SHA-256.
A description chooses its template by its semantics (`crates/tensor/model/src/desc.rs`, `Desc::template`): GPT-2's
for `intgpt2-v1`; the template of the decoders with rotated queries and keys for `intgemma3-v1`, in Gemma 3's form
(milestone M29), and for `intllama3-v1`, in Llama 3's (milestone M30, `specs/SPEC-0005-integer-llama3.md`). The guest
refuses a description whose semantics it does not have, and one that names an operation it has no module for, with
what it misses (`Desc::missing`). Llama 3.2 1B is proved on the laptop (milestone M30); Llama 3.1 8B's form, whose
embedding is untied, on synthetic models (M30), and the model's request of 16 + 16 tokens on a rented machine's
CPUs, its tamper cases on the laptop (milestone M31). The two Llama
descriptions were made again in milestone M30, with their semantics, from the same configuration files. Llama 3.1
8B Instruct's (milestone M44) was made from the configuration file of the copy that the inference-proofs benchmark
pins for its rung of Llama 3.1 8B (`scripts/m30-setup.sh 8b-instruct`): its fields are Llama 3.1 8B's but the
model's name, so the two have one shape and differ in their weights, which `R` names. The
descriptions were made from the configuration files alone, never from weights. Gemma 3 270M is Google's model,
released under the Gemma Terms of Use (https://ai.google.dev/gemma/terms); whoever runs `scripts/m10-setup.sh` is
bound by them. Llama 3.2 1B, Llama 3.1 8B and Llama 3.1 8B Instruct are Meta's models, released under Meta's Llama
3.2 and Llama 3.1 Community License Agreements; whoever runs `scripts/m30-setup.sh` is bound by them. These files hold no weights and
no text of the models.

## Format 1

ASCII, one field a line, each line ending in a line feed (no carriage return), the last one too. A line that starts
with `#` is a comment, and blank lines are allowed; both count in the SHA-256, as every byte does (`.gitattributes`
keeps the files' bytes as they are on every checkout). Every field is there once, in the order of the table, as its
key, one space, and its words separated by single spaces. Integers are decimal, without a sign or leading zeros. A
real number that a field takes from `config.json` (an epsilon, a base of the rotation) is kept as `config.json`
writes it and is not read by this build.

| Key | Words |
|---|---|
| `format` | `1` |
| `model` | a name |
| `semantics` | the integer semantics identifier a claim must give (`intgpt2-v1`, `SPEC-0003`), or `none` while none is specified |
| `layers`, `width`, `heads`, `kv-heads`, `head-size`, `mlp-width`, `vocab`, `context` | the sizes |
| `exp-table`, `activation-table` | the entries of the integer semantics' table `EXP` and of the activation's (`GELU` in `SPEC-0003`), or `none` |
| `embedding` | `tied` or `untied`, then `scale sqrt-width` where the embedding is multiplied by the square root of the width |
| `positions` | `learned` or `none` |
| `norm` | `layernorm`, `rmsnorm` or `rmsnorm offset-one` (the gain `1 + w`): every norm of the model |
| `norm-eps` | the epsilon, as `config.json` writes it |
| `attention-bias` | `all` (the queries', keys', values' and the output's), `qkv` or `none` |
| `qk-norm` | `none` or `yes`: a norm on each head's queries and keys |
| `rotation` | `none`, or a rule (`default`, `llama3`, `yarn`, ...) and its words as `config.json` gives them |
| `window` | `none`, or the window's size, `layers`, and the layers it holds in |
| `post-norms` | `none` or `yes`: a norm on the attention's and the MLP's outputs before each residual |
| `mlp` | `plain` or `gated` |
| `mlp-bias` | `yes` or `no` |
| `activation` | `gelu-tanh`, `gelu`, `silu` or `relu` |
| `softcap` | `none`, or the soft caps' words |

The reader is `Desc::parse` in `crates/tensor/model/src/desc.rs`; its tests hold GPT-2 124M's file to
`Sizes::GPT2` and to the text `gpt2_text` writes, and the three others to the operations they need. The operations
are those of library v1 (`docs/08-model-coverage.md`, section 4).

## Making one

```sh
convert/.venv/bin/python -I -m intgpt2.describe CONFIG NAME SOURCE > descriptions/NAME.txt
```

`CONFIG` is the model's `config.json`; `SOURCE` names where it was read, a repository and a commit, written into the
comments. What `config.json` does not say is the architecture's, from its code in Hugging Face Transformers at commit
`8a5c7dd`. An architecture the converter does not know is refused. The host's commands read GPT-2 124M's file unless
the variable `DESCRIPTION` names another.
