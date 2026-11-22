# tests

Data shared by the tests of the integer GPT-2 (`specs/SPEC-0003-integer-gpt2.md`). The tests themselves
live with the code: `convert/tests/` (Python), `crates/model/tests/`, `crates/host/tests/` and
`crates/sp1/tests/` (Rust; the unit tests of `crates/claim` are in its source file).
`scripts/test-all.sh` runs them all.

No weights and no vocabulary file of GPT-2 are here, and no integer weights file made from them. Three
kinds of data here were made with GPT-2: the token ids in `prompts/` and the prompt of `requests/`, which
are what GPT-2's tokenizer gives for this repository's own text; the SHA-256 digests in `expected/` and
`requests/`, of the integer weights file and of the converted model's logits and top tokens; and the
greedy replies in `expected/` and `requests/`, token ids that the converted GPT-2 124M wrote. `vectors/`
and `fixtures/` are made without the GPT-2 files. The prompts were written for this repository.

| Folder | What | Made by |
|---|---|---|
| `prompts/` | The prompt set of the fidelity measure: 20 original prompts as text (`prompts.json`) and as GPT-2 token ids (`prompts.tokens.txt`), so that nothing but the Python tokenizer step needs the tokenizer. `long.tokens.txt` is one sequence of 1,024 tokens, the prompts' ids one after the other, for a full-length pass; it is not part of the fidelity figure | written by hand; ids by `python -I -m intgpt2.tokens encode` |
| `vectors/` | Test vectors for each primitive of SPEC-0003, edge cases included, computed with plain Python integers | `python -I -m intgpt2.vectors --out tests/vectors` |
| `fixtures/` | Three small synthetic models (`synth-a`, `synth-b`, `synth-c`: seeded random numbers, see the top of `convert/intgpt2/synth.py`) with token sequences, every logit, the residual stream after each half block, and the output of the `digests` and `greedy` commands, all from the NumPy reference | `python -I -m intgpt2.synth --out tests/fixtures` |
| `expected/` | What the Rust command printed for the converted GPT-2 124M on the development machine: digests of the logits of the 20 prompts and of the 1,024-token sequence, and the greedy replies. The first line of each file is the commitment of the weights file they belong to. `scripts/m1-exit-test.sh` compares a run with them when it has the same weights file | `target/release/intgpt2 digests` and `greedy`, without `--layers` |
| `requests/` | The request of the M2 exit test, `gpt2-16x16.txt`: the commitment of the weights file it belongs to, the semantics identifier, the first 16 token ids of prompt `p01` as the prompt, and the greedy reply of 16 tokens that the converted GPT-2 124M wrote to them on the development machine. `scripts/m2-exit-test.sh` makes the request again from the weights file it finds and says whether it is this one | `target/release/intgpt2 make-request --weights out/gpt2-int.bin --tokens tests/prompts/prompts.tokens.txt --id p01 --prompt 16 --new 16` |

Token files are text: one sequence per line, an identifier and then the token ids, separated by single
spaces; lines starting with `#` are comments. A request file is text as well: a line `commitment` with 64
hexadecimal digits, a line `semantics` with the identifier, and the lines `prompt` and `reply` with token
ids (`parse_request_file` in `crates/host/src/lib.rs`).

The Python tests regenerate `vectors/` and `fixtures/` and fail if a tracked file differs from what the
generators write now. To change a vector or a fixture, change the generator and run the two commands
above from the repository root with `convert/.venv/bin/python`.
