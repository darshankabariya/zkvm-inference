# tests

Data shared by the tests of the integer GPT-2 (`specs/SPEC-0003-integer-gpt2.md`) and of the check of
its matrix products (`specs/SPEC-0002-checked-matmul.md`). The tests themselves live with the code:
`convert/tests/` (Python), `crates/model/tests/`, `crates/check/tests/`, `crates/host/tests/`,
`crates/sp1/tests/` and `crates/verifier/tests/` (Rust; the unit tests of `crates/claim` are in its source
file). `scripts/test-all.sh` runs them all. The exceptions are `m5/`, `m13/`, `m14/`, `stage4/` and `serving/`: the
tests of the scripts of milestone M5, of `model/m13_precompile.py`, `model/m14_verifier.py` and
`model/stage4_b.py`, and of `model/serving.py` and the serving scripts, are in those folders themselves.

The tamper tests of milestone M4 (`crates/host/tests/tamper.rs`, `crates/sp1/tests/tamper.rs`,
`scripts/m4-exit-test.sh`) add no data here. Each starts from a request of this folder, a synthetic
model or `requests/gpt2-16x16.txt`, and makes its changed weights, claims and hints in memory; the
places it changes, and the seeds of its samples, are in the code and in its output.

No proof is here. The proofs of part A of milestone M5 are made by `scripts/m5-exit-test.sh` under the
ignored `out/m5`, and the tests that need them (`crates/verifier/tests/real.rs`) are run by it; a plain
`cargo test` lists them as ignored. The proofs of GPT-2 124M of part B and of milestone M6 were made on a
rented GPU machine and are kept outside git; their SHA-256 are in `research/runs/M5-exit-test.md` and
`research/runs/M6-exit-test.md`.

No weights and no vocabulary file of GPT-2 are here, and no integer weights file made from them. Three
kinds of data here were made with GPT-2: the token ids in `prompts/` and the prompt of `requests/`, which
are what GPT-2's tokenizer gives for this repository's own text; the SHA-256 digests in `expected/` and
`requests/`, of the integer weights file and of the converted model's logits and top tokens; and the
greedy replies in `expected/` and `requests/`, token ids that the converted GPT-2 124M wrote. `vectors/`
and `fixtures/` are made without the GPT-2 files. The prompts were written for this repository. No hints
of GPT-2 124M are here either: the results of its matrix products are written under the ignored `out/`
when a script needs them.

| Folder | What | Made by |
|---|---|---|
| `prompts/` | The prompt set of the fidelity measure: 20 original prompts as text (`prompts.json`) and as GPT-2 token ids (`prompts.tokens.txt`), so that nothing but the Python tokenizer step needs the tokenizer. `long.tokens.txt` is one sequence of 1,024 tokens, the prompts' ids one after the other, for a full-length pass; it is not part of the fidelity figure | written by hand; ids by `python -I -m intgpt2.tokens encode` |
| `vectors/` | Test vectors for each primitive of SPEC-0003, edge cases included, computed with plain Python integers | `python -I -m intgpt2.vectors --out tests/vectors` |
| `vectors/check.txt` | Test vectors for the check of SPEC-0002, computed with plain Python integers and hashlib: reduction modulo 2^61 - 1, the seed, entries of challenge vectors, the kernel sum, and for small examples of each of the three checks the operands, the product and the sums both sides must give | `python -I -m intgpt2.checkvec --out tests` |
| `fixtures/` | Three small synthetic models (`synth-a`, `synth-b`, `synth-c`: seeded random numbers, see the top of `convert/intgpt2/synth.py`) with token sequences, every logit, the residual stream after each half block, and the output of the `digests` and `greedy` commands, all from the NumPy reference | `python -I -m intgpt2.synth --out tests/fixtures` |
| `fixtures/*.hints.txt` | For every request of the guest's tests on a synthetic model (the first four tokens of a sequence and its recorded greedy reply): the number of hints, their SHA-256, the seed of the challenges and, since milestone M7, the digest of the hints the seed is derived from, read from `vectors/digests.txt`; from the NumPy forward pass. The Rust witness must write the same hints | `python -I -m intgpt2.checkvec --out tests` (after `vectors/digests.txt`) |
| `vectors/digests.txt` | Since milestone M7: the digest of the hints of SPEC-0002, section 6 (SP1's Poseidon2 sponge), of the hints of every request above and of lists of values that try the padding, computed natively with SP1's permutation. The Python oracle and the tests of the top-level workspace cannot compute it and read it from here; `crates/sp1/tests/digest.rs` holds every line to the guest's precompile in SP1's executor | `crates/sp1/target/release/intgpt2-sp1 digests > tests/vectors/digests.txt` |
| `expected/` | What the Rust command printed for the converted GPT-2 124M on the development machine: digests of the logits of the 20 prompts and of the 1,024-token sequence, and the greedy replies. The first line of each file is the commitment of the weights file they belong to. `scripts/m1-exit-test.sh` compares a run with them when it has the same weights file | `target/release/intgpt2 digests` and `greedy`, without `--layers` |
| `requests/` | The request of the M2, M3 and M4 exit tests, `gpt2-16x16.txt`: the commitment of the weights file it belongs to, the semantics identifier, the first 16 token ids of prompt `p01` as the prompt, and the greedy reply of 16 tokens that the converted GPT-2 124M wrote to them on the development machine. `scripts/m2-exit-test.sh`, `scripts/m3-exit-test.sh` and `scripts/m4-exit-test.sh` make the request again from the weights file they find and say whether it is this one | `target/release/intgpt2 make-request --weights out/gpt2-int.bin --tokens tests/prompts/prompts.tokens.txt --id p01 --prompt 16 --new 16` |
| `requests/gpt2-512x512.txt` | The request of the yardstick's size, run in mode checked at milestone M3: the first 512 token ids of `prompts/long.tokens.txt` as the prompt, and the greedy reply of 512 tokens that the converted GPT-2 124M wrote to them on the development machine. `scripts/m3-extra-runs.sh` makes it again and says whether it is this one. Milestone M6 proved it, on a rented GPU machine, and verified the proof against this file | `target/release/intgpt2 make-request --weights out/gpt2-int.bin --tokens tests/prompts/long.tokens.txt --id long1024 --prompt 512 --new 512` |
| `requests/gpt2-64x64.txt` | The request of 64 + 64 tokens: the first 64 token ids of `prompts/long.tokens.txt` as the prompt, and the greedy reply of 64 tokens that the converted GPT-2 124M wrote to them on the development machine. Milestone M5 proved it with the program of M3, from an untracked file of the same bytes; after milestone M8 it was proved with the program of M7 (`research/runs/M8-64x64.md`). `scripts/m5-bundle.sh` makes it again and says whether it is this one | `target/release/intgpt2 make-request --weights out/gpt2-int.bin --tokens tests/prompts/long.tokens.txt --id long1024 --prompt 64 --new 64` |
| `m5/` | Milestone M5. `test_scripts.py`: tests of the scripts for the GPU machine, with made-up `nvidia-smi` output and stand-ins for the prover and the verifier, and of `scripts/m12-gpu-all.sh` in a made-up bundle with stand-ins for the card, the set-up, the proofs and the serving runs (which runs it makes, with `--gpt2-only` and without, and the gate of the control); of `change.py`, on a made-up proof file; and of `scripts/m5-gpu-verify.sh`, with a stand-in for the verifier. `test_m5_proof.py`: tests of `model/m5_proof.py` on `made-up-gpu-run.txt` and `made-up-cpu-run.txt`, of its options `--bases` and `--m6` (milestone M6), and that without options it prints what the record of M5 quotes. `test_m12_proofs.py`: tests of `model/m12_proofs.py` on `made-up-m12-record.md` (a run without a verified proof, a run made twice, the control, the two GPU servers, a batch beside one request, the full request with its serving run), and that the record of M12 quotes what the script prints; and on `made-up-m12-machines.md` (two machines whose runs have the same labels) and the record of the full requests proved again. `change.py`: makes the changed copies of a proof and a request that the verifier must refuse, for `scripts/m5-exit-test.sh` and `scripts/m5-gpu-verify.sh`. **Every line of the made-up files was written by hand and says so; no number in them is a measurement** | written by hand |
| `serving/` | The time to serve GPT-2 124M (`research/runs/serving-time.md`). `test_serving.py`: tests of `model/serving.py` on `made-up-serve-log.txt` (a line seen twice, the faster level, the request served alone, the stretches of samples, the multiples against the recorded proving times), on lines it must refuse, and on the record; that `scripts/serve-gpt2.py` is the file that ran and parses its options without vLLM, and that `scripts/serve-gpt2-gpu.sh` parses. **Every line of the made-up file was written by hand and says so; no number in it is a measurement** | written by hand |
| `m14/` | Milestone M14. `test_m14_verifier.py`: tests of `model/m14_verifier.py`: the two openings counted from SP1's parameters, the counts of a request, the bands of D-024; on a record it writes in a temporary file, which says in its first line that it is made up: the unit costs, and a missing line, a line twice with other figures, calls of SP1's precompiles that the input does not ask for and a figure that is not its line's own difference, each refused; and the script on the record of M14. **No number of the made-up record is a measurement** | written by hand; the made-up record by the test |
| `stage4/` | Roadmap item 9, build B of Stage 4. `test_stage4_b.py`: tests of `model/stage4_b.py`: which values each of the three fields holds, and that every signed value leaves room for the offset; the cells and lookups of each gadget; that the product results the plan covers are the hints of each model less the scores Gemma's local blocks do not use; that the verifier's gas is under D-024's line for both models and grows with the cells and with shorter columns; that the time on a card falls as the share of its datasheet rates rises and that the H200 is taken without sparsity; and the script itself with its `--check` against `docs/07-stage4-build-b.md`, which stops if any change it tries takes the verifier over the line. It needs no downloaded file. |

**The second architecture (milestone M10)**, the integer Gemma 3 of
`specs/SPEC-0004-integer-gemma3.md`, has its data beside GPT-2's, each file with `gemma3` in its name.
No weights, tokenizer or configuration file of Gemma 3 is here, and no integer weights file or hints
made from them. As for GPT-2, three kinds of data were made with the model: token ids of this
repository's own texts, which are what the model's tokenizer gives for them with its
beginning-of-sequence token first; SHA-256 digests; and greedy replies that the converted model wrote.
The model is Google's Gemma 3 270M, released under the Gemma Terms of Use (https://ai.google.dev/gemma/terms) with
the Gemma Prohibited Use Policy; `scripts/m10-setup.sh` downloads it, and whoever runs that script is bound by
both (`research/evidence/gemma3-findings.md`, section G6).

| File | What | Made by |
|---|---|---|
| `prompts/gemma3.prompts.tokens.txt`, `prompts/gemma3.long.tokens.txt` | The 20 prompts of `prompts.json` as token ids of Gemma 3's tokenizer, 1,059 in all, each sequence starting with token 2; and one sequence of 1,024 ids, the prompts one after the other with one such token at the start, which is twice the window of a local block | `python -I -m intgpt2.gemma3.tokens encode` and `long`; `scripts/m10-setup.sh` holds them to the tokenizer |
| `vectors/gemma3-*.txt` | Test vectors of what SPEC-0004 adds to SPEC-0003: RMSNorm, the rotation, the attention weights inside a window, the hidden values of the MLP, entries of the rotation tables; computed with plain Python integers and decimal arithmetic | `python -I -m intgpt2.gemma3.vectors --out tests/vectors` |
| `fixtures/gemma3-synth-{a,b,c}.*` | Three small synthetic models of the second architecture (seeded random numbers; the top of `convert/intgpt2/gemma3/synth.py` says what each is for: more query heads than key-value heads, a window of a few positions, every clamp reached), with the same kinds of file as GPT-2's fixtures, `.hints.txt` included | `python -I -m intgpt2.gemma3.synth --out tests/fixtures`, and `intgpt2.checkvec` for the hints |
| `vectors/digests.txt` | gained the lines of the requests on those three models | `intgpt2-sp1 digests` |
| `expected/gemma3-int.*` | What the Rust command printed for the converted Gemma 3 270M on the development machine: digests of the logits of the 20 prompts and of the 1,024-token sequence, and the greedy replies | `intgpt2 digests` and `greedy`; compared by `scripts/m10-exit-test.sh` |
| `requests/gemma3-16x16.txt`, `requests/gemma3-512x512.txt` | The two requests of milestone M10: 16 token ids of prompt `p01` and 512 of the long sequence, each with the greedy reply of the converted model | `intgpt2 make-request`; both proved at part B of M10 |
| `requests/gpt2-16x16-p02.txt` to `-p08.txt`, `requests/gemma3-16x16-p02.txt` to `-p08.txt` | Since milestone M12, for the batch of eight requests in one proof: for each model, 16 token ids of prompts `p02` to `p08` with the greedy reply of 16 tokens of the converted model, made as the request of `p01` was. With `MODEL-16x16.txt` they are the eight requests of the batch, in that order | `intgpt2 make-request ... --id p02 --prompt 16 --new 16`, and so on |
| `prompts/long.second.tokens.txt`, `prompts/gemma3.long.second.tokens.txt`; `requests/gpt2-512x512-b.txt`, `requests/gemma3-512x512-b.txt` | Since milestone M12, for a batch of two requests of 512 + 512 tokens: the second half of each long sequence, its tokens 512 to 1,023, as a sequence `long1024b` of its own (no new text), and the request made of it with the converted model's greedy reply of 512 tokens. The second model's sequence does not start with its beginning-of-sequence token, which a request need not | `awk` over the long sequence, as the file's first lines say; `intgpt2 make-request ... --id long1024b --prompt 512 --new 512` |
| `vectors/check.txt`, lines `batchseed` | Since milestone M12: the seed of a batch of requests (SPEC-0002, section 6), for one, two, three and eight requests, among them the same tokens as one request, as two, and as the same two in the other order. All seeds of the file changed at M12 with the tag `intgpt2-check-v3`, and with them the challenge entries and the sums that depend on them, and the seeds of `fixtures/*.hints.txt` | `python -I -m intgpt2.checkvec --out tests` |

Token files are text: one sequence per line, an identifier and then the token ids, separated by single
spaces; lines starting with `#` are comments. A request file is text as well: a line `commitment` with 64
hexadecimal digits, a line `semantics` with the identifier, and the lines `prompt` and `reply` with token
ids (`parse_request_file` in `crates/host/src/lib.rs`).

The Python tests regenerate `vectors/` and `fixtures/` and fail if a tracked file differs from what the
generators write now. To change a vector or a fixture, change the generator and run the three commands
above from the repository root with `convert/.venv/bin/python`.
