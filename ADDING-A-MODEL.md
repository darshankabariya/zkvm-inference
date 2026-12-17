# Adding a model

For someone who wants another model proved. The short answer, with build B, the current design: a model is a
description, not a program. One guest program verifies the proof of every model whose description it can read, and the
prover goes through a library of operations; a model whose operations the library has needs a description and its
integer weights, and nothing else of the program. A model that needs an operation the library lacks needs that
operation added, which changes the program. Three models are proved that way so far: GPT-2 124M, Gemma 3 270M and
Llama 3.2 1B. **No security claim is made** for the checks or for anything built on them (`SECURITY.md`).

Gemma 3 270M is Google's model, released under the [Gemma Terms of Use](https://ai.google.dev/gemma/terms) with the
[Gemma Prohibited Use Policy](https://ai.google.dev/gemma/prohibited_use_policy). `scripts/m10-setup.sh` downloads it, and
whoever runs that script is bound by both. GPT-2 124M was released by OpenAI under its
[Modified MIT License](https://github.com/openai/gpt-2/blob/9b63575ef42771a015060c964af2c3da4cf7c8ab/LICENSE).
Llama 3.2 1B and Llama 3.1 8B are Meta's models, released under Meta's Llama 3.2 and Llama 3.1 Community License
Agreements; `scripts/m30-setup.sh` downloads them from Meta's repositories, and whoever runs that script is bound by
them. Nothing of these models is tracked here.

## With build B: a description, and the operations it names

Build B (`docs/07-stage4-build-b.md`, section 15) proves a model through a library of operations, one module each, and
its guest has been one program for every model a description names since 11 Dec 2026
([`descriptions/README.md`](descriptions/README.md)). Today the library holds GPT-2 124M's operations and, since
milestones M29 and M30, those of the decoders whose queries and keys are rotated, in Gemma 3's form and in Llama 3's: a
description of one of these at other sizes, within their bounds, is proved by that program as it is, and any other is
refused, the guest naming the operations it lacks. Which operations library v1 adds, and which models they would
cover, is [`docs/08-model-coverage.md`](docs/08-model-coverage.md). What adding a model takes, as Gemma 3 270M (M29) and
Llama 3.2 1B (M30) were added:

1. **The model's files and terms.** Pin a revision, write down what the files say and what the licence asks, with
   where each fact was read (`research/evidence/`), and download them with a set-up script that holds each to a pinned
   hash (`scripts/m30-setup.sh`). No weights, tokenizer or configuration file is ever tracked.
2. **Its description**, one text file made from the model's `config.json` by `convert/intgpt2/describe.py`
   (`descriptions/llama-3.2-1b.txt`). A description changes no program, but a change to any byte of a tracked one
   changes its SHA-256, which a verifier compares.
3. **Its integers.** An integer specification ([`specs/SPEC-0005-integer-llama3.md`](specs/SPEC-0005-integer-llama3.md)
   is the newest template), a converter (`convert/intgpt2/llama3/`), a reference of the forward pass with no floating
   point and a second in plain integers for small models, and a crate (`crates/llama3`); build B's witness is held to
   that crate stage by stage, and the integer model's fidelity is measured before any proof (96.88 % for Llama 3.2 1B,
   `research/runs/M30-llama3.md`).
4. **The operations it lacks, if any.** A module of the library each (`crates/tensor/model/src/ops`, its prover's part
   in `crates/tensor/model-prove/src/ops`, its tamper cases under its name), chosen by the description. This changes
   the guest program: its runs are recorded again and the verifier of `main` then refuses the proofs of the program
   before (`CLAUDE.md`, "Build B's recorded program"). The modules added for Gemma 3 and Llama 3 left GPT-2 124M's
   statement as it was, digest for digest (the test of `crates/tensor/model/src/gpt2.rs`).
5. **Proofs.** A request of 16 + 16 tokens on a laptop's CPU first (`scripts/m30-llama3.sh` for Llama 3.2 1B), then
   the full request of 512 + 512 tokens on a rented GPU, with its serving time on the same machine
   (`scripts/m32-gpu.sh`). A rental needs a stated cost in GPU-hours and the maintainer's decision first.

Llama 3.1 8B (`descriptions/llama-3.1-8b.txt`; `plan/ROADMAP.md`, "Now", item 4b) ran on a rented machine's CPUs
with 755 GiB and no GPU, which the maintainer chose so that its float model, 32 GB in float32, loads whole: its request
of 16 + 16 tokens was proved there, verified natively and in SP1's executor, and its tamper cases were
refused on the laptop (milestone M31, `research/runs/M31-llama3-8b.md`). Its full request is not proved; the record
counts its memory against one H200.

## With the first design: a new guest program

With the first design, the release `v0.1.0`, a new model is a new guest program, with an integer specification and
a converter behind it; SP1, the claim format and the verifier's code stay as they are. The rest of this file is about
the first design, written from the one time it was done, when Gemma 3 270M was added beside GPT-2 124M, so it says what
that took and what it found, not what any model takes. The record of that work is
[`research/runs/M10-exit-test.md`](research/runs/M10-exit-test.md); the code is described in
[`crates/README.md`](crates/README.md), "A second architecture".

## Does your model fit?

The check knows three kinds of product, and a model must be made of them
([`specs/SPEC-0002-checked-matmul.md`](specs/SPEC-0002-checked-matmul.md), section 4):

| Kind | What it is | In both models so far |
|---|---|---|
| a product with a weight matrix | activations times an int8 matrix | the attention projections, the MLP's matrices, the output head |
| the scores of a head | a query against the keys of the positions up to it | one per query head |
| the mix of a head | attention weights times the values of the positions up to it | one per query head |

What both models share beyond that: decoder-only, greedy decoding, int8 weight matrices, activations of at most
14 bits and a sign, every true result of a product within 32 bits, at most 1,024 positions. A model inside
those lines needs no new check. Outside them it is open:

- **Another kind of product** (a convolution, attention over another sequence) needs a new check: a new section
  of SPEC-0002, new code in `crates/check`, and bounds for its sums. Not tried.
- **Wider operands** need the bounds of the check's sums shown again (`python3 -I model/m3_bounds.py`;
  SPEC-0002, section 7).
- **A much larger model** does not fit one proof as built. The cost is the question the research is about
  ([`docs/02-designs.md`](docs/02-designs.md)).

Everything that is not a matrix product (norms, activations, rotations, tables, the arg-max) is ordinary
integer code in the guest, so a new kind of norm or activation is new model code, not a change to the check.
Gemma 3 brought RMSNorm, rotary positions, a sliding window, and one key-value head shared by four query heads;
none of them touched the check's arithmetic.

## What it took, by area

What git counts for the second model (`python3 -I model/m10_touched.py`; derived from `git diff --numstat`),
every area of its 148 files:

| Area | New files | Changed | Lines added | Lines removed |
|---|---|---|---|---|
| The specification | 1 | 0 | 565 | 0 |
| Converter and Python references | 13 | 7 | 1,693 | 24 |
| The new model's crate | 6 | 0 | 916 | 0 |
| The new guest program (its lockfile included) | 7 | 0 | 1,424 | 0 |
| The new build of the verifier (its lockfile and links) | 13 | 0 | 2,327 | 0 |
| Tests and their data | 42 | 7 | 3,944 | 5 |
| The host side of the prover | 1 | 12 | 632 | 140 |
| Scripts | 5 | 7 | 1,029 | 88 |
| The cost model | 2 | 2 | 880 | 27 |
| Documents and records | 2 | 15 | 6,492 | 38 |
| The first verifier's lockfile (one package, which only its tests reach) | 0 | 1 | 8 | 0 |
| **The check** | 0 | 3 | **154** | **0** |
| **The first model's crate** | 1 | 1 | **53** | **0** |
| The first guest program, the claim, the verifier's code, SP1's versions | 0 | 0 | 0 | 0 |

The two rows in bold are the finding. The check had counted its hints and sized its checks from GPT-2's
configuration, which a model with one key-value head for four query heads does not fit. It gained two generic
functions that take the sizes from the model instead, and the first model's crate gained the struct that
states them. No existing line changed, and GPT-2's guest program is the same file as before. So "a new model
is a new program, not a new prover" held for SP1, the claim format and the verifier's code, and not in its
strict form for the check. A third model of the three kinds above should need neither change again; that has
not been shown.

## The steps

Each step names the files that the second model added. Read them as the template.

**1. The model's files and terms.** Pin a revision. Write down what the files themselves say (shapes,
configuration, tokenizer) and what the licence asks of this repository, with where each fact was read:
`research/evidence/gemma3-findings.md`. Assert nothing from memory. No weights, tokenizer or configuration
file is ever tracked; a set-up script downloads them and holds each to a pinned hash (`scripts/m10-setup.sh`).

**2. The integer specification, first.** `specs/SPEC-0004-integer-gemma3.md` is the template: a semantics
identifier and a magic for the weights file; the forward pass in integers, primitive by primitive; the layout
of the weights file and its validity rules; the table of the matrix products with a bound for every result;
the order and the number of the hints. It must be exact enough to implement twice with the same integers. A
change to any integer later needs a new semantics identifier.

**3. The Python side** (`convert/intgpt2/gemma3/`): the converter, which is the only place where floating
point is allowed; the NumPy reference of the forward pass, with no floating point; a second reference in plain
Python integers for small models; generators of synthetic models and test vectors; the float reference; the
fidelity report. Fidelity is measured here, before any zkVM: Gemma 3 270M's integer model picks the float
model's top token at 1,015 of 1,059 positions, 95.85 % (counts measured, percentage derived). The plan's stop
rule was 80 %.

**4. The model in Rust, as a crate of its own** (`crates/gemma3`): `no_std` with `alloc`, no floating point,
the forward pass with the same `start` and `extend` as the first model's, every matrix product through the
trait `Products` of `crates/model`. It must be a crate of its own: model code added inside `crates/model`
changed the file of GPT-2's guest program, although no instruction of that program differed.

**5. Tell the check the sizes.** State the model's `Shape` (`crates/model/src/shape.rs`): how many results
each of the seven products has per position. `hint_len_of` and `Checked::batch` of `crates/check` take it
from there (the guest of each model calls `Checked::batch` with its model's `Shape` and the sizes of the
requests; one request is a batch of one). The order of the hints is the order of the calls of the forward pass, which is fixed in one place
(`intgpt2_check::calls`). If the model does something the first two do not, decide it in the specification so
that the order stays one order: in Gemma 3's blocks with a window, the scores before the window are still
hinted and checked, and then not used.

**6. The host side** (`crates/host/src/arch.rs`): the commands tell the architecture from the first bytes of the
weights file. For the tamper tests, write the order of the hints out a second time from the specification
alone (`Layout` in `crates/host/src/tamper.rs`); a test compares it with the forward pass.

**7. The guest program** (`crates/guest-gemma3`): the steps of `crates/guest/src/main.rs` with the new model:
hash the weights file, require the commitment, hash all the hints, derive the seed, run the forward pass with
every product checked, require each reply token to be the top token, commit the claim. A Cargo workspace of its
own, which reaches the other crates through symbolic links in its folder so that the program is the same file
in every checkout. `crates/sp1/build.rs` compiles it.

**8. A build of the verifier for the new program** (`crates/verifier-gemma3`): the verifier's sources by
symbolic links, with a `program.txt` of its own, which `intgpt2-sp1 vkey --arch gemma3` prints. A verifier
accepts proofs of one program, so each model has its build. The code is the same.

**9. Tests, each with the case it covers.**

- The implementations give the same integers: NumPy, Rust, plain Python integers on small models, and the
  guest. On the real model: every logit of the 20 prompts, the greedy replies, one sequence of 1,024 tokens.
- The guest in both modes equals the native forward pass on synthetic models; every claim and every hint it
  must refuse is refused, for its reason; each guest refuses the other's claims.
- The tamper cases on the real model: 29 of 29 ended as expected for Gemma 3 270M, 27 of them refusals
  (measured). That shows that these changes were refused, nothing about changes that were not tried.
- **The programs that were there before must still be the same files**: `crates/sp1/tests/program.rs` and
  `crates/sp1/tests/gemma3.rs`. Run them after every change under `crates/model`, `crates/check`, `crates/claim` or a
  guest. A function in `crates/check` that is not generic, or a second `impl` block there, changed GPT-2's
  file.

**10. Measure in the executor, then prove.** Cycles and prover gas of 16 + 16 tokens and of the full request in
SP1's executor (`scripts/m10-exit-test.sh`, at commit `cc8f146`); a proof of a synthetic model on the CPU, accepted by the new
verifier and refused by the others; then, on a GPU machine, the two real proofs (`scripts/m5-bundle.sh`,
`m5-gpu-setup.sh` and `m5-gpu-run.sh` with `--model`), each verified on a laptop; and the model's serving time
on the same kind of card, for the multiple (`scripts/serve-gemma3-gpu.sh`). Renting a machine is in none of
the scripts.

**11. Record it.** One transcript under `research/runs/`, the derived figures from a script under `model/`,
the table of what the model touched, and every document that a result contradicts.

## What the second model found about cost

| The full request, 512 + 512 tokens | Gemma 3 270M | GPT-2 124M | The first over the second | Grade |
|---|---|---|---|---|
| Cycles in SP1's executor | 30,433,454,400 | 18,836,985,890 | 1.616 | measured; ratio derived |
| Prover gas | 38,556,036,711 | 21,618,071,690 | 1.784 | measured; ratio derived |
| Proving, one L40S each, other machines | 5,254.337 s | 2,484.701 s | 2.115 | measured, one proof each; ratio derived |
| Shards of the execution | 6,858 | 3,548 | 1.933 | measured; ratio derived |

**A large vocabulary cost more proving time than its prover gas predicted, with the programs as they were
then.** The table is of the programs as they were when the second model was added. Its proof took 1.186
times GPT-2's proving time scaled by the ratio of gas, and the proof of 16 + 16 tokens 1.498 times (derived).
What grew was the number of shards. As far as it was read in SP1's source, a shard ends when its trace reaches
a size, and every word of memory that a shard touches for the first time adds to that trace; the check's one
pass over a weight matrix went column by column, and for a head matrix of 262,144 rows every step of that pass
touched words that were new to the shard (`research/evidence/sp1-findings.md`, section H16). The two models
had also been proved on different machines.

The pass was then reworked for both models, block after block of 1,024 rows, in the same new programs that
let a claim hold several requests, and both were proved on one machine (`research/runs/M12-exit-test.md`; `python3 -I model/m12_stage2.py --proofs`):

| On one machine, the new programs | Gemma 3 270M | GPT-2 124M | The first over the second | Grade |
|---|---|---|---|---|
| 16 + 16 tokens, the new program (the reworked pass and a claim of several requests) against the same model's program before | 0.705 times the time; 1,230 shards against 1,873 | 0.953 times the time; 559 shards against 594 | | measured, one proof each; ratios derived |
| Proving the full request | 5,627.036 s | 3,185.269 s | 1.767 | measured, one proof each; ratio derived |
| Prover gas of the full request | 38,160,813,209 | 21,435,735,219 | 1.780 | measured; ratio derived |
| Shards of the full request | 6,205 | 3,507 | 1.769 | measured; ratio derived |

On that machine the proving time of the two models followed their prover gas. That machine was slower than
the two of the first table (by 1.191 and 1.328 times on the programs before, derived from one proof on each),
so the times of the two tables are not set against each other as they stand. The two full requests of this
table were made with a patched build of SP1's GPU server, which is not SP1's code and showed no gain; the
zkVM, its proof system and its verifier are SP1's own. Proved again on a faster machine with SP1 as released
(0.774 and 0.747 times this table's machine on the programs before), they took 4,340.115 s for Gemma 3 270M
and 2,466.357 s for GPT-2 124M, the first 1.760 times the second (measured, one proof each; ratios derived;
`research/runs/M12-full-requests.md`).

If your model has a large vocabulary, the check's pass is written for it now. A pass of your own over a large
table, in the model's code, would meet the same cost: read memory in the order it is stored.

## What you would hand in

A pull request with the specification, the code and tests above, the record of the runs, and the table of what
the model touched from `git diff --numstat`. Say which model it is, under which licence or terms it is
released, and that none of its files is tracked. See [`CONTRIBUTING.md`](CONTRIBUTING.md).
