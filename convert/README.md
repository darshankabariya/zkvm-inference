# convert

Python side of the integer GPT-2: the converter, the NumPy reference of the forward pass, the float
reference and the fidelity report. The definition is `specs/SPEC-0003-integer-gpt2.md`.

Set-up: `scripts/m1-setup.sh` from the repository root (BUILDING.md, "Set up"). The environment is
`convert/.venv`, built by `uv` from `pyproject.toml` and `uv.lock`; the package `intgpt2` is installed
into it in editable form. Commands are run from the repository root as
`convert/.venv/bin/python -I -m intgpt2.<module>`; each module's first lines say what it does and how to
call it.

| Module | What it is |
|---|---|
| `forward.py` | the forward pass of SPEC-0003 in NumPy: integers only. The reference implementation |
| `weights.py` | the weights file: layout, reading, writing, validity rules, and the model commitment |
| `convert.py` | converter: published float weights to the integer weights file. The only place where floating point touches the model |
| `tables.py` | the exp and GELU tables, in decimal arithmetic |
| `floatmodel.py` | a float64 copy of GPT-2 that the converter calibrates with |
| `floatref.py` | the float reference of the fidelity report: the published model, unchanged, in PyTorch |
| `fidelity.py` | the fidelity report: top-token agreement of the integer model with the float reference |
| `run.py` | digests of logits and greedy replies, printed like the Rust command `intgpt2` prints them |
| `tokens.py` | token files; the one place that calls the tokenizer |
| `refint.py` | the forward pass a second time in plain Python integers, as a test oracle |
| `checkref.py` | the check of the matrix products (`specs/SPEC-0002-checked-matmul.md`, milestone M3) a second time, in plain Python integers and hashlib: field, seed, challenges, the hints of a request from the NumPy forward pass, and mode checked as a whole for small models. A test oracle for `crates/check` |
| `synth.py`, `vectors.py` | generators of `tests/fixtures/` and `tests/vectors/` |
| `checkvec.py` | generator of `tests/vectors/check.txt` and of `tests/fixtures/*.hints.txt`, from `checkref.py` |
| `ablate.py` | a float experiment: which matrix costs fidelity when stored as int8 |

`calibration/` holds the calibration text of the converter: twelve short passages written for this
repository, as text and as token ids. `tests/` are the unit tests that need no download;
`tests_download/` those that need GPT-2 124M under `attachments/raw/gpt2/`.

Only `floatref.py`, `tokens.py` (its `encode` and `check` commands), the loading of the published weights
and `tests_download/` need the packages of the optional group `float` (PyTorch, transformers,
safetensors). Everything else needs NumPy only.

## The second architecture: `intgpt2/gemma3/` (milestone M10)

The same roles for the integer Gemma 3 of `specs/SPEC-0004-integer-gemma3.md`, in a sub-package. Set-up:
`scripts/m10-setup.sh` (`BUILDING.md`, "Set up"), which adds the optional group `gemma3` (SentencePiece,
for the model's own tokenizer file) and downloads Gemma 3 270M into the ignored `attachments/raw/gemma3/`.
The model is Google's, released under the Gemma Terms of Use (https://ai.google.dev/gemma/terms) with the
Gemma Prohibited Use Policy (https://ai.google.dev/gemma/prohibited_use_policy); whoever runs that script is
bound by both.

| Module | What it is |
|---|---|
| `gemma3/forward.py` | the forward pass of SPEC-0004 in NumPy: integers only. The reference implementation |
| `gemma3/weights.py` | the weights file of the second architecture: layout, reading, writing, validity rules |
| `gemma3/convert.py` | converter: the published weights (bfloat16) to the integer weights file |
| `gemma3/tables.py` | the rotation tables of both bases, in decimal arithmetic |
| `gemma3/floatmodel.py` | a float64 copy of the model that the converter calibrates with, written from the code of transformers that `research/evidence/gemma3-findings.md`, section G3, names |
| `gemma3/floatref.py` | the float reference of the fidelity report: the published model in transformers, in float32 |
| `gemma3/tokens.py` | token files from the model's `tokenizer.model`, with the beginning-of-sequence token first, and the check that a `tokenizer.json` gives the same ids |
| `gemma3/refint.py` | the forward pass a second time in plain Python integers, as a test oracle |
| `gemma3/synth.py`, `gemma3/vectors.py` | generators of the fixtures and vectors of the second architecture |
| `arch.py` | which architecture a weights file is, by its magic; `run.py`, `fidelity.py`, `checkref.py` and `checkvec.py` serve both through it |

`tests/test_gemma3.py` needs no download; `tests_download/test_gemma3.py` needs the model's files and holds
the token ids, the configuration, the two bases of the rotation, the float copy and the window of the local
blocks to transformers. The token ids of the prompts and of the calibration text for this model are
`tests/prompts/gemma3.prompts.tokens.txt` and `calibration/gemma3.calibration.tokens.txt`.
