# zkvm-inference: rules for AI coding assistants

These rules are for an AI coding assistant working in this repository; they hold for human contributors too. Read
`README.md` first, then `docs/README.md` (the research map), `plan/DECISIONS.md` and `BUILDING.md` (the map of the
repository, set-up, tests, and how each number is reproduced).

## The repository is public

- Public sources only. No personal data, no private correspondence, no credentials, no internal notes.
- Do not copy third-party pages, papers, data or source files into tracked files. Cite them: a link, and a date or
  commit. Raw copies go in `attachments/raw/`, which git ignores. Short quotations, marked as quotes and attributed,
  are fine.
- About other systems: cite, compare like with like, disparage none, say what was not verified. An estimate for a
  workload a system was not built for is not a benchmark of that system; say so where it could be read that way.
- No rental provider is named and no dollar figure is computed from a provider's prices (D-014). Costs are
  GPU-hours.
- Wherever a reader-facing document names Gemma 3 270M, it says once that the model is Google's, released under the
  Gemma Terms of Use (https://ai.google.dev/gemma/terms), and that whoever runs `scripts/m10-setup.sh` is bound by
  them. No logo, no wording that suggests endorsement.
- Wherever a reader-facing document names Llama 3.2 1B or Llama 3.1 8B, it says once that they are Meta's models,
  released under Meta's Llama 3.2 and Llama 3.1 Community License Agreements (the wording of
  `descriptions/README.md`), and that whoever runs `scripts/m30-setup.sh` is bound by them. Their weights are
  downloaded from Meta's repositories only, never from a copy.
- Exception, approved by the maintainer on 21 Dec 2026: Llama 3.1 8B Instruct, the model of the inference-proofs
  benchmark's 8B rung, is downloaded without a token from the copy that the benchmark pins,
  `unsloth/Llama-3.1-8B-Instruct` at revision `4699cc75b550f9c6f3173fb80f4703b62d946aa5`, by
  `scripts/m30-setup.sh 8b-instruct`, which stops unless each of its ten files has the size and SHA-256 that the
  benchmark's workload `l1-l31-8b-p512-o512` lists. Its four weight files and their index are, byte for byte, those of
  Meta's `meta-llama/Llama-3.1-8B-Instruct` at revision `0e9e39f2` (Hugging Face's listing, 20 Dec 2026). It is Meta's
  model, under Meta's Llama 3.1 Community License Agreement. Nothing else is taken from a copy.

## Numbers

- Every number has a grade: measured, derived, projected or asserted (definitions in `README.md`), and a source: a
  link with a date or commit, or a script in this repository.
- Derived numbers come out of a script under `model/`. If you compute a new one, add it to a script and quote its
  output; do not leave arithmetic only in prose. A count or a rate that one script has is imported by the others.
- Never present a derived number as measured. Vendor figures are asserted until reproduced. State assumptions next to
  the numbers that depend on them.
- When a figure changes: change the script, rerun it, update every document that quotes it (search for the old
  value), and add a line to `research/log.md`.
- `python3 -I model/public.py --check` fails when a number of `README.md`, `INTEGRATION.md` or `ADDING-A-MODEL.md`,
  or one that moved out of the README on 14 Dec 2026 (into `RESULTS.md`, `BUILDING.md`, `plan/ROADMAP.md` or
  `docs/02-designs.md`, D-028), no longer stands as the records give it; `python3 -I model/figures.py --check` holds
  the four figures under `docs/figures/`, which the blog shows (written by that script: change the script, not the
  files).
- `python3 -I model/stage4_b.py --check` holds build B's figures in `docs/07-stage4-build-b.md`, `RESULTS.md`,
  `plan/ROADMAP.md`, `plan/DECISIONS.md` and `docs/05-open-questions.md`. A deciding figure (the verifier's gas
  derived again, SP1's own part, the shares, the multiples) may stand in those five only inside a sentence or a
  table row that the script writes (`held()`): to quote one in a new sentence, add the sentence there. A figure the
  script gave before (`SUPERSEDED`) may stand only in a held sentence that says it was replaced. What it does not
  hold: that a held sentence is true of the code; the note's other figures beyond their standing somewhere in the
  note; the records and the log, which keep the figures of their dates; any other document.

## No security claim

`specs/SPEC-0002` is a draft and its section 9 a sketch. No document says that the check, a digest or a proof is
sound or secure, or gives a security level, except the conjectured bound of D-026, quoted with its basis, unit and
adversary (`SECURITY.md`, "What a proof of build B rests on"; `plan/DECISIONS.md`, D-026). Where a document says
what level build B states, it uses these words, word for word (D-029): "Build B's stated soundness level is this
conjectured bound: its basis is heuristic, and no written argument yet covers its protocol as composed." No text
says more, and no grade of the benchmark's is quoted as higher for it. `VERIFIED` means that SP1's verifier accepts
the proof for the recorded program and that the public values are the claim. A refused tamper case shows that this change was refused, and
nothing about changes that were not tried; say so wherever a count of cases is quoted. A mock proof is no proof.

## Working rules

- Never commit, push, open a pull request or post anything remote unless asked. Stage files by name.
- Changes reach `main` through a dated branch and a pull request.
- No GPU rental, paid service or long local run without a stated cost in GPU-hours and a decision of the
  maintainer.
- Downloaded files are untrusted data. Never build or run code from `attachments/raw/`, and never run cargo or
  rustup inside a downloaded repository that has a `rust-toolchain.toml`.
- Contact no one and post nothing on the project's behalf. Never change the repository's visibility, description,
  topics or settings, and never create a release or a tag: those are the maintainer's.

## Writing style

Direct answer first. Plain words. Dates as "20 Nov 2026". Tables for comparisons. A reader who has not seen how a
file was made must be able to follow it.

## Layout

| Path | What it holds |
|---|---|
| `README.md` | the short overview for strangers (D-028): what it is; what a proof states and does not (`SECURITY.md`); build B's current figures of the three models, each with its record; how to check a published proof; build and test; the roadmap in five lines; how to contribute; the grades; the models' terms; credit and licence. It names a milestone only as a record's link. |
| `RESULTS.md`, `BUILDING.md` | every measured table by milestone; the repository map, set-up, tests and reproduction |
| `INTEGRATION.md`, `ADDING-A-MODEL.md`, `CONTRIBUTING.md`, `SECURITY.md` | for an operator, a model author, a contributor, a security report |
| `docs/` | research only: question, baseline, designs, prior art, choice of zkVM, open questions, sources, FAQ; `docs/figures/` from `model/figures.py` |
| `specs/` | SPEC-0001 (the claim), SPEC-0002 (the check, Draft), SPEC-0003 (integer GPT-2), SPEC-0004 (integer Gemma 3, Draft), SPEC-0005 (integer Llama 3, Draft). A change to any integer needs a new semantics identifier. |
| `plan/` | `ROADMAP.md` (the stages, numbered anew on 14 Dec 2026 (D-027), then Now, Next, Later; the README's section "Roadmap" summarises it, changed in the same pull request), `DECISIONS.md`, `ARCHITECTURE.md` (its "Data flow" numbers the guests' comments), `BUILD-PLAN.md` (a pointer to the milestone plans in git) |
| `research/` | `log.md` (what was done and found, newest last), `evidence/` (readings of primary sources), `runs/` (one record per milestone exit test, M16's named `M16-cards.md`, plus `serving-time.md`, `M8-64x64.md`, `M12-full-requests.md`, `M15-q34-rerun.md`, `M15-review-rerun.md`, `M15-q35-rerun.md`, `M17-block.md`, `M18-model.md`, `M19-full.md`, `M20-card.md`, `M21-card.md`, `M22-card.md`, `M23-card.md`, `M24-guest.md`, `M25-card.md`, `M26-card.md`, `M26-h200.md`, `M27-card.md`, `M27-h200.md`, `M28-general.md`, `M28-compare.md`, `M29-general.md`, `M29-gemma3.md`, `M30-general.md`, `M30-llama3.md`, `M31-llama3-8b.md`, `M32-h200.md`, `M33-general.md`, `M33-fix.md`, `M34-h200.md`, `M35-h200.md`, `M36-card.md`, `M36-h200.md`, `M37-general.md`, `M37-layout.md`, `M38-census.md`, `M38-h200.md`, `M39-laptop.md`, `M40-session.md`, `M41-laptop.md`, `M43-h200.md`, `M44-instruct-8b.md`, `adapter-rehearsal.md`, `fidelity-gate.md`, `rtx-pro-6000-gpt2.md`) |
| `model/` | the scripts that derive every figure from the records |
| `convert/` | Python: converters, NumPy and float references, fidelity reports, the Python oracle of the check |
| `crates/` | the Rust prover; `crates/README.md` describes it |
| `scripts/` | `test-all.sh`, the exit tests, set-up, the scripts of the GPU machine, `verify-release-b.sh` |
| `tests/` | data shared by the tests; tests of the scripts |
| `descriptions/` | the models' descriptions that build B's guest reads (format 1, `descriptions/README.md`), one file a model, made from its `config.json` by `convert/intgpt2/describe.py` |
| `release/` | the SHA-256 and notes of each release; the proofs are release assets, never tracked (D-016) |
| `programs/` | the three recorded guest programs as built, each the file its `program.txt` records (`programs/README.md`) |
| `out/` | what converters and exit tests write; ignored, like `attachments/raw/` |

The scripts under `model/` and the tests under `tests/` parse the records by their headings and tables (for example
`### Step NAME:` in the record of M7, `## Machine N: ` in `M12-full-requests.md`). Do not rename or move a heading
or a table of a record.

## The two guest programs

`crates/guest` (GPT-2 124M) and `crates/guest-gemma3` (Gemma 3 270M) are SP1 programs, each with its own file, key
and verifier build (`crates/verifier`, `crates/verifier-gemma3`). Each verifier's `program.txt` holds the SHA-256 of
the guest's file and the hash of its verifying key; a proof verifies only against the program that made it.

- **A change under `crates/guest`, `crates/guest-gemma3`, `crates/model`, `crates/gemma3`, `crates/claim` or
  `crates/check` changes a program, even a moved line** (panic messages carry file and line). A changed guest needs
  its runs recorded again with their scripts, then a new `program.txt`, and the verifiers of `main` then refuse the
  proofs of `v0.1.0`, which still verify at the tag. `crates/sp1/tests/program.rs` and `crates/sp1/tests/gemma3.rs`
  hold both files to their `program.txt`; run them after any change under those folders. A new `program.txt` comes
  with its file in `programs/`, in the same pull request (`tests/programs/test_programs.py`). The compiler's output for
  the first guest depends on more than its own code: a non-generic function or a second `impl` block in
  `crates/check` changed it once (M10).
- The guests reach `model`, `claim` and `check` through symbolic links in their own folders; do not replace them by
  `../` paths. `crates/sp1/build.rs` makes the build independent of the checkout's folder.
- Workspaces: the top-level one (`model`, `gemma3`, `llama3`, `claim`, `check`, `host`) needs nothing of SP1;
  `crates/guest`, `crates/guest-gemma3`, `crates/sp1`, `crates/verifier` and `crates/verifier-gemma3` are each their
  own, and so are `crates/tensor`, `crates/tensor-guest` and `crates/tensor-host` (milestone M15, build B's first
  slice: a third SP1 program, never a recorded one, with its own key; since M17 `crates/tensor` also holds `full` and
  `full-prove`, the verifier and the prover of one block of GPT-2, and `crates/tensor-full-guest` is a fourth SP1
  program, the block's verifier, never a recorded one, with its own key; since M18 it also holds `model` and
  `model-prove`, the verifier and the prover of a whole request of GPT-2, and `crates/tensor-model-guest` is a fifth
  SP1 program, the whole request's verifier, with its own key, recorded since 9 Dec 2026: "Build B's recorded program"
  below), `crates/tensor-model-verifier` (its verifier), `crates/tensor-gpu` (roadmap item 13's bench for an NVIDIA
  card: no SP1; its card's code is built by nvcc on a rented machine only), and `crates/tensor-card` (the passes of
  the whole request's prover on a card, milestones M20 and M21: its host's build in C++ through `cc`, its card's
  through nvcc under the feature `cuda` on a rented machine only). The
  verifiers depend on `sp1-verifier` and not on the SP1 SDK, `crates/host` or protoc. SP1 crates are pinned `=6.10.0`
  (commit `d83ed91`); read SP1's source at that tag before using a part of its API, and note what was read in
  `research/evidence/sp1-findings.md`. The feature `experimental` of SP1's crates stays off.
- The model commitment is SHA-256 of the weights file (D-009), computed in one place per language and once in the
  guest. The seed and the challenges are SHA-256, in `crates/check/src/challenge.rs`; the digest of the hints and of
  the logits is SP1's Poseidon2 (D-011), through the trait `Sponge`. No constant of the permutation is written down
  here. The guest hashes all hints before it derives any challenge.
- A failed check is a panic, exit code 1 (D-010). Run the guest with gas estimation on when the exit code matters:
  SP1 6.10.0 reports none without it (`research/evidence/sp1-findings.md`, H11).

## Build B's recorded program

Since 9 Dec 2026 build B's guest of a whole request, `crates/tensor-model-guest`, is recorded too: its file is
`programs/tensor-model-guest`, its record `crates/tensor-model-verifier/program.txt`, and its verifier
`crates/tensor-model-verifier`. Since 11 Dec 2026 (milestone M28) it is one program for every model a description
names (`descriptions/`): it reads the model's description and commits its SHA-256; since M29, of GPT-2's template and
of the rotated decoders' (Gemma 3 270M), and since M30 of that template in Llama 3's form too (Llama 3.2 1B),
recorded again each time. Since M33 (13 Dec 2026) its challenges are drawn from three words of the transcript a
coordinate, with a proof of work of 16 bits before the lookups' challenges and before each opening's queries
(`crates/tensor/model/src/draw.rs`, `opening.rs`; proof version 7); the slice's and the block's proofs keep
`crates/tensor/verify`'s draws. Since M34 (13 Dec 2026) the release `release/v0.2.0/` names M34's proof of
GPT-2 124M's full request, of M33's program, made on one H200 (`scripts/verify-release-b.sh`,
`research/runs/M34-h200.md`). Since M37 (18 Dec 2026) the request's columns are laid out block by block
(`crates/tensor/model/src/layout.rs`) and RMSNorm's quotient is held by form; the program is recorded again, and
the verifier of `main` refuses M34's proof as another program's: it verifies at the tag `v0.2.0` (and at commit
`580aee0`) with that commit's script. M27's proof, of the program recorded on 9 Dec 2026, which the draft named
before, verifies at commit `a7ec9be` with that commit's script and is refused by the verifier of `main` as another
program's; so are M32's proofs, of M30's program, which verify at commit `61a87bc`.

- **A change under `crates/tensor-model-guest`, `crates/tensor/model`, `crates/tensor/full` or `crates/tensor/verify`
  changes this program, even a moved line.** `crates/tensor-host/tests/program.rs` then fails until the file and
  `program.txt` are written again (`tensor model-program` prints the size, the SHA-256 and the key's hash; `bytes32`
  in the verifier's `src/program.rs` packs the hash's eight words), and the verifier of `main` refuses M27's proof,
  which still verifies at the commit that recorded it. A new proof needs a GPU: a stated cost in GPU-hours and a
  decision first.
- The verifier compares the public values in order: the claim, `C` (reported, nothing required), the SHA-256 of the
  model's description (GPT-2 124M's, `descriptions/gpt2-124m.txt`, unless `--description` names another; until M28
  the nine sizes). The description is the reader's duty (`SPEC-0001`, section 10;
  `research/review-2026-12-09-verifier.md`, F1): never drop that comparison, here or in a document that tells a reader
  how to check a proof of build B. A change to a byte of a description changes its SHA-256, comments included: a tracked
  description is changed only with every document and test that quotes its SHA-256.
- Its `read` and `open`, `src/program.rs` and its `tests/forged.rs` are copies of `crates/verifier`'s: a change to one
  is made in the other. `tests/claim.rs` holds its claim to `crates/tensor/model/src/claim.rs`, its expected
  description to GPT-2 124M's as the guest reads it and the `id` written in `SPEC-0001` to `Sizes::id`;
  `tests/record.rs` holds the tracked files to M37's record, and `tests/real.rs` M27's proof to M27's program. It
  depends on `sp1-verifier` and not on the SP1 SDK or protoc.

## Implementations that must agree

- Integer GPT-2: `convert/intgpt2/forward.py`, `crates/model`, and on small models `refint.py`. Integer Gemma 3:
  `gemma3/forward.py`, `crates/gemma3`, `gemma3/refint.py`, and the guest; since M29 also build B's witness of the
  rotated template (`crates/tensor/model-prove/src/rotary.rs`), held to `crates/gemma3` stage by stage. Integer Llama
  3 (since M30): `llama3/forward.py`, `crates/llama3`, `llama3/refint.py` on small models, and build B's witness of
  the rotated template in Llama 3's form, held to `crates/llama3` stage by stage. The check: `crates/check` in the
  guest, natively (`intgpt2-sp1 check`), and `convert/intgpt2/checkref.py`. Change the specification first, then all
  of them, then the generators of `tests/vectors/` and `tests/fixtures/`.
- No floating point in `crates/model`, `crates/gemma3`, `crates/llama3` or the three `forward.py`; the converters may
  use it.
- Every matrix product goes through the trait `Products` (`crates/model/src/product.rs`); the checked guest replaces
  its implementation. The order of the hints follows the calls of the forward pass (`intgpt2_check::calls`);
  `Layout` in `crates/host/src/tamper.rs` writes it out from the specification, independently. Keep it independent.
- Every accumulation in `crates/check` needs a bound in `model/m3_bounds.py`. The pass over a weight matrix
  (`field::pass`, blocks of 1,024 rows) must give the values of `pass_by_columns`, which stays for the tests.
- A claim is a batch (`crates/claim`, `Batch`): a version field, then one or more requests; `Claim` is a batch of
  one. Do not add a second encoding: change the version. Whoever verifies one request of a batch needs every request
  of it.
- Tamper cases ask for the reason, not only a failure: exit code 1, no public values, the panic's file and message
  word for word (`Reason::guest_message` repeats the guest's messages, so a reworded message fails on purpose).
- The bench of roadmap item 13: `crates/tensor-gpu/include/zk/`, compiled for the host and the card, must give what
  `crates/tensor/prove` gives; `tests/agree.rs` holds the host's build to the prover, and `bench check` holds the card
  to the host before `bench time` takes any time. A change to the prover's passes is made in both.
- The passes of `crates/tensor-card`, compiled for the host and the card, must give the proof of
  `crates/tensor/model-prove`'s CPU prover word for word: its `tests/engine.rs` holds the host's build (and the
  card's, under the feature `cuda`) to it, and step 4 of `scripts/m20-gpu.sh` holds the card's before any time is
  taken. A change to the prover's passes is made in both. What goes to a rented machine for items 14 and 15 is listed
  in `scripts/m20-paths.sh`, held to the run by `tests/m20/test_scripts.py`. After a change to that kit
  (`crates/tensor-card`, `scripts/m20-*.sh`, `scripts/m32-gpu.sh`, `scripts/m34-gpu.sh`, `scripts/m36-*.sh`, `scripts/m38-gpu.sh`, `scripts/m38-bundle.sh`, `scripts/m39-gpu.sh`, `scripts/m39-bundle.sh`, `scripts/m40-session.sh`, `scripts/m40-peaks.py`, `scripts/m41-card.sh`, `scripts/m43-gpu.sh`, `scripts/m43-session.sh`, `scripts/m43-bundle.sh`, `scripts/serve-ladder.py`, `model/m20_card.py`, `model/m22_card.py`, `model/m23_card.py`, `model/m25_h200.py`, `model/m26_card.py`, `model/m27_card.py`, `model/m32_plan.py`, `model/m32_h200.py`, `model/m34_h200.py`, `model/m38_plan.py`, `model/m39_plan.py`, `model/m43_plan.py`, `model/m43_h200.py`) run
  `scripts/m20-local.sh`.
- The card's table (`crates/tensor-card/cuda/card.cu`) keeps scratch memory for one caller: every function of it
  takes the lock `ONE_CALLER` for its whole call, and on a card the tests of `tests/engine.rs` take turns (`turn`).
  A new function of the table takes the lock too. The timers of `src/profile.rs` wrap the table and change no
  argument: a timer that changes the proof's bytes is taken out (roadmap item 16).
- Since M36 the card's table can also make the Merkle trees (`CARD_TREES=card`) and GPT-2's witness
  (`CARD_WITNESS=card`), off by default; the CPUs' ways stay. A change to the witness of GPT-2's template is made in
  `crates/tensor/model-prove` and in `crates/tensor-card/include/card/witness.cuh`; `tests/witness.rs` holds them
  together, cell for cell. The permutation's constants come from SP1's crate at run time (`sp1_perm`): write none down.
- Since M38's first part (18 Dec 2026) the engine can also hold every cell at its class by form
  (`crates/tensor/model-prove/src/widths.rs`), `R` as its int8 entries and a side table, and make the request's
  columns again where they are read (`Memory::All`); since its second part, N of GPT-2's blocks held at once and the
  others made again by the card where a pass reads them (`Memory::Blocks`, with `CARD_WITNESS=card`), each block's
  makings counted (`Makings`). `CARD_MEMORY=all` or `CARD_MEMORY=N` switches them on (`crates/tensor-host/src/card.rs`),
  off by default, and `tests/engine.rs` holds their proofs to the CPU prover's; `tests/witness.rs` holds a block made
  again to the CPU's, cell for cell. Since M40 (19 Dec 2026) `CARD_SP1=after` has `tensor card-session` make every tensor
  proof before SP1's client starts, and give the card back between (`card_memory`, the pool trimmed and the table's
  own buffers freed, under `ONE_CALLER`); `beside`, M35's order, is the default, and `tests/session.rs` holds the two
  orders' proofs to each other. Since M43 (20 Dec 2026) `CARD_SP1=overlap` makes request k's SP1 proof beside request
  k + 1's tensor proof, one SP1 proof at a time, and under the memory by form a session makes `R`'s copy once and hands
  it from each request's engine to the next (`RHeld`, `keep_r`, `give_r`); `tests/session.rs` holds every order and
  setting to `card-prove`'s bytes with SP1's prover `mock` (a mock proof is no proof), and `tests/rcopy.rs` the copy,
  packed on the host, to the table's pack byte for byte. A value outside its class is an error that names its kind and column, never a truncation. New
  buffers are the engine's `Buf`s, so that `bufs_peak` counts them; `tensor model-memory-form` counts them from a
  description (`research/runs/M38-census.md`, `model/m38_census.py`), and a change to what the engine holds is made
  there too.
- Since M39 (19 Dec 2026) the card's table also makes the witness of Llama 3's form of the rotated template
  (`CARD_WITNESS=card`), a block at a time, and the setting N makes Llama's blocks again; Gemma 3's form stays the
  CPUs'. A change to that witness is made in `crates/tensor/model-prove` (`rotary.rs` and its `ops`) and in
  `crates/tensor-card/include/card/lwitness.cuh` and `src/lwitness.rs`; `tests/witness.rs` holds them together, cell
  for cell. Its products are int8 products of operands cut into pieces of 7 bits, with 32-bit sums (cuBLAS's on a
  card): `model/m39_int8.py` derives that no sum reaches 2^31 at any size the statement takes, and `tests/gemm.rs`
  holds the pieces' products to plain integer products; a change to a product's operands or to the statement's
  bounds is checked there first.
- What goes to a rented machine for item 13 is listed in `scripts/m16-paths.sh`, and nothing else of the repository
  goes: a file the run reads is added there, and `tests/m16/test_scripts.py` holds the list to the run. After a
  change to the kit (`crates/tensor-gpu`, `scripts/m16-*.sh`, `model/m16_cards.py`) run `scripts/m16-local.sh`.
- The variant of M13 (`crates/check/src/wide.rs`, features `sums-uint256` and `sums-uint256-selftest`) is never a
  recorded program. A change to the check is made in both; `cargo test -p intgpt2-check --features
  sums-uint256-selftest` holds them together.

## Claims that need their qualifier

- "A new model is a new program, not a new prover" is quoted only with what M10 found: the check and the first
  model's crate gained lines, none changed (`python3 -I model/m10_touched.py`).
- Machines differ. Never set a time of one machine beside another's without the control's ratio; never write that
  M12 made GPT-2 124M's full request faster to prove. A faster machine also serves faster, so it does not lower a
  multiple by itself. Figures made with the patched GPU server say so beside them.
- A multiple of serving cost is of one request proved alone, on 512 + 512 tokens, unless the sentence says "per
  request of a batch". Read `research/evidence/benchmark-batching.md` before writing what the benchmark allows.
- M13's figures are of SP1's executor, not proving times; its table is projected, "if proving time follows prover
  gas". SP1's 256-bit multiply-add costs more prover gas than the loop: never write that it makes a proof cheaper.
- A CPU proof of a synthetic model says nothing about GPT-2 and predicts no GPU.
- Build B's figures of a full request from `model/m16_cards.py` and `model/stage4_b.py` are projected. The full
  requests proved since are M19's on the laptop's CPU, M20's on one L40S and M21's on one H200 (`model/m19_full.py`,
  `model/m20_card.py`): a multiple of M20's or M21's is a measured time over serving, beside the L40S's control or the
  H200's lack of one, and never stands as a projection's. Since M16 build B's passes ran on one L40S and one H200, one
  at a time, on synthetic input. A multiple of `model/m16_cards.py` rests on their measured unit times and, for the
  work the bench did not time, on the serving run's share of a card's peak rates; one of `model/stage4_b.py` is at
  that share throughout. The share is an assumption and not a bound: say so beside each multiple, with the L40S's
  control or the H200's lack of one.
- The verifier's gas of build B derived again depends on the form of the lookup arguments. Quote it with its form:
  the figure for one instance an argument as the form the slice's verifier runs since Q35 (one tree; a full
  request's is projected, its segments at the leaves priced by an assumption), and beside it the two forms the
  slice's code gave before Q35. Never write that the gas is under D-024's line without the form.
- Since M23 and M25 the full request is also proved with the lookups' inputs read on the card and the lighter guest
  (`model/m23_card.py`, `model/m25_h200.py`). M23's multiple on the L40S divides by the serving time of M12's third
  machine, another machine: quote it with the control. M25's on the H200 has both halves measured on one machine:
  quote it beside the multiple over the benchmark's serving time, which is asserted, and say that the serving
  set-up is untuned and did not fill the card. Never write that a card is under the goal without saying which
  serving time the multiple divides by.
- Since M26 and M27 the Merkle trees are made many states of SP1's permutation to a call and the witness's cells
  are copied a run at a time (`model/m26_card.py`, `model/m27_card.py`), in a build for the rented machine's own CPU
  (`-C target-cpu=native`, the records' line BUILD). Each exit test is of its own machine: quote a time of M26 or
  M27 beside M23's or M25's with the control, and only the trees' two ways (M26's run `single`) as of one machine.
  The L40S's multiples divide by the serving time of M12's third machine; the H200's by the serving time measured
  on the same machine, which differs from one rented machine to the next, quoted beside the multiple over the
  benchmark's, which is asserted. The arithmetic of 8 Dec's plan (2,220 and 3,960 times, `model/m22_card.py`) is
  projected: never write that a measured multiple reached it or missed it as a forecast.
- The whole request's verifier's gas measured since M24 (159,705,017 PGU with the input rows) is of the card's
  proof of GPT-2 124M's full request, in the form of one tree a lookup argument at a piece of 2^28: quote it with
  the form and the piece. It is SP1's executor's estimate, not a proving time: set it beside SP1's step only where
  both were measured, and beside M20's or M21's step with the two machines' controls.
- Since M34 GPT-2 124M's serving on the same machine is in 32-bit floats, the benchmark's way, over the ladder's
  rungs 1 to 1,024: its top rung, 2,048 requests at once, did not run (vLLM 0.32.0 takes at most 1,024 prompts a
  request). Quote M34's multiple with the dtype, and Gemma 3 270M's and Llama 3.2 1B's of M32, in bfloat16 and of
  M30's program, with theirs. One proof each: no spread is known.
- M36's figures are of `tensor card-session` run by itself, not of the benchmark's prove call: set them beside M35's
  session (73.575 s a reply) or M36's own session with the switches off, never beside M35's 74.054 s or 5,364 times
  without saying so. A figure through the adapter is projected until a run measures it.
- The stop rule on the guest's units is read on the units M14 measured. The fold's 3.54 is over a price of the note,
  not over a unit of M14.

## Never tracked

Model weights, tokenizers or configuration files of GPT-2, Gemma 3 or Llama 3; integer weights files; hints; float
references' output; proofs; `.prove.txt` logs. Tracked: token ids of this repository's own texts, digests, and the
greedy replies of the integer models. The prompts (`tests/prompts/`) and calibration text (`convert/calibration/`)
were written for this repository: add no third-party text to them. No Hugging Face token in any file or on a rented
machine.

## Tests

- `scripts/test-all.sh` runs every test, in 13 steps; `--quick` skips what needs the downloaded models or a proof,
  the exit tests of M1, M15, M17 and M19 (steps 10 to 13). Its first step runs every script under `model/` and the
  three `--check`s.
- CI (`.github/workflows/cpu-tests.yml`) runs the steps that need neither SP1's toolchain nor a downloaded model.
  Since 19 Dec 2026 they are jobs that run at once, and the job `cpu`, which merges read, passes only if every one
  passed: `checks` (steps 1 and 7, and the two rules below), `rust` (steps 2 and 6), `python` (step 5, step 9's tests
  of the scripts), `verifiers` (step 9's three), `gpu-kits` (`scripts/m16-local.sh`, `scripts/m20-local.sh
  --no-cargo`), and the two longest cut into shards: `tensor` (`crates/tensor`'s `cargo test`, by test file of
  `tensor-model-prove`) and `card` (`crates/tensor-card`'s, three tests of `tests/engine.rs` alone and the rest). A
  shard is skipped when the same inputs have passed it before: its key is the SHA-256 of the compilers' versions and
  of every tracked file but `*.md`, `*.py` and `scripts/`, and a marker is kept in the Actions cache under it once it
  passes; the job's summary says which way it went. So the tests of those two crates, and of every crate they reach
  by path, read no document, Python file or script and start no program: `checks` fails when one of their `.rs` files
  names one, and a test that needs such a file takes it into the key first. `checks` also fails when a test file of
  `tensor-model-prove` is in no shard or in two, or when the shard `rest` of `card` does not skip exactly the tests run
  alone. A new test file of `tensor-model-prove` goes into a shard's list; a new test elsewhere is in a shard `rest`
  already. `scripts/m20-local.sh` with no argument runs its four parts, as `scripts/test-all.sh` does; `--cargo` runs
  part 1, `--no-cargo` parts 2 to 4. Running the workflow by hand (`workflow_dispatch`) runs every shard.
- The exit tests of the milestones on `main` are under `scripts/` (`m1-exit-test.sh`, `m15-exit-test.sh`,
  `m17-exit-test.sh`, `m19-exit-test.sh`; `BUILDING.md` lists them and the runs of later milestones); run them on a
  clean tree, after `scripts/m1-setup.sh`. Since M19 the whole request's exit test is `m19-exit-test.sh`, which needs
  free disk space for its mapped files (`research/runs/M19-full.md` gives their size). The exit tests and runs of the
  first design's finished milestones (M0, M2 to M5, M7, M9, M10, M12 to M14), M18's exit test, `spike/` and
  `patches/` were removed from `main` on 14 Dec 2026 and are at commit `cc8f146` (`research/log.md`, 14 Dec 2026);
  their records stay. Do not bring them back to `main`: run one at that commit. `scripts/m16-local.sh` checks the kit of
  roadmap item 13 on the laptop (it needs clang), and rehearses `scripts/m16-gpu.sh` with stand-ins for the card's
  tools (`tests/m16/test_scripts.py`); `scripts/m16-gpu.sh` itself runs only on a rented card. `scripts/m20-local.sh`
  does the same for the kit of roadmap items 14 and 15, with the host's passes held to the CPU prover
  (`tests/m20/test_scripts.py`); `scripts/m20-gpu.sh` runs only on a rented card.
- The slice's verifier and guest (`crates/tensor/verify`, `crates/tensor-guest`) are held by
  `crates/tensor/prove/tests/checks.rs` (every check made to fire) and `crates/tensor-host/tests/tamper.rs` (the 21
  cases, each for its reason). A moved line in either crate changes the slice's guest program and the lines its
  tamper cases record: after one, run `scripts/m15-exit-test.sh` and write a new record.
- The block's verifier and guest (`crates/tensor/full`, `crates/tensor-full-guest`, and `crates/tensor/verify`, which
  the block's verifier reaches) are held by `crates/tensor/full-prove/tests/` (a block of the synthetic models equal
  to `crates/model`'s, verified, a changed word at each place refused, the tamper cases natively) and
  `crates/tensor-host/tests/block.rs` (the 28 cases in the guest, each for its reason). A moved line in them changes
  the block's guest program and the lines its tamper cases record: after one, run `scripts/m17-exit-test.sh` and write
  a new record (`research/runs/M17-block.md`, read by `model/m17_block.py`).
- The whole request's verifier and guest (`crates/tensor/model`, `crates/tensor-model-guest`, and `crates/tensor/full`
  and `crates/tensor/verify`, which it reaches) are held by `crates/tensor/model-prove/tests/` (a whole request of
  the synthetic models at pieces that cut domains across lookup arguments, its witness equal to `crates/model`'s,
  verified, a changed word at each place refused, the 54 tamper cases natively, three of them of the description,
  three of the proofs of work (M33) and one of a column of the wrong part (M37),
  the claim's bytes against `crates/claim`'s field by field, the mapped store's proof equal to the one made in
  memory, `R` by streaming equal to `R` made in memory; since M29 the same of the Gemma-shaped synthetic models in
  `tests/gemma3.rs`, their witness equal to `crates/gemma3`'s, with the 60 tamper cases of the rotated template; since
  M30 the same of the Llama-shaped synthetic models in `tests/llama3.rs`, their witness equal to `crates/llama3`'s,
  with the 58 tamper cases of Llama 3's form, and in `tests/mapped.rs` the proofs made with `R`'s values read from
  the mapped weights file equal to those made with `R` laid out) and `crates/tensor-host/tests/model.rs`, `gemma3.rs`
  and `llama3.rs` (the 54, the 60 and the 58 cases in the guest, each for its reason). A
  moved line in them changes the whole request's guest program and the lines its tamper cases record: after one, run
  `scripts/m19-exit-test.sh` and write a new record (the last is `research/runs/M37-general.md`, read by
  `model/m19_full.py` when given its path; `research/runs/M33-general.md`, `research/runs/M30-general.md`,
  `research/runs/M29-general.md`,
  `research/runs/M28-general.md`,
  `research/runs/M24-guest.md`, read by `model/m24_guest.py`, and `research/runs/M19-full.md` keep their programs and
  figures), and run `scripts/m30-llama3.sh` for Llama 3.2 1B, Gemma 3 270M's request with `R`'s values from the
  mapped file and GPT-2 124M against the build before (`research/runs/M30-llama3.md`, read by `model/m30_llama3.py`;
  `research/runs/M29-gemma3.md`, read by `model/m29_gemma3.py`, keeps M29's). A change of the transcript, which
  makes every proof another, was run instead with `scripts/m33-fix.sh` (M33: GPT-2 124M against the build before
  and the other way of its change, Gemma 3 270M's and Llama 3.2 1B's requests and tamper cases;
  `research/runs/M33-fix.md`, read by `model/m33_fix.py`). A change of the request's layout was run with
  `scripts/m37-layout.sh` (M37: the three builds, M33's, RMSNorm's quotient alone and M37's, on GPT-2 124M's,
  Gemma 3 270M's and Llama 3.2 1B's requests, the layouts of the four descriptions, and the two rotated models'
  tamper cases; `research/runs/M37-layout.md`, read by `model/m37_layout.py`). A change in `crates/tensor/full` or
  `crates/tensor/verify` changes this program too.
- Since M28 each operation of the whole request is a module of the library (`crates/tensor/model/src/ops`, with its
  prover's part in `crates/tensor/model-prove/src/ops` and its tamper cases under its name in `tamper.rs`), and the
  statement of GPT-2 124M is the one before the library, digest for digest (`gpt2.rs`'s test): a module added for
  another model leaves GPT-2's statement as it is. A description is read by `crates/tensor/model/src/desc.rs` and
  written by `convert/intgpt2/describe.py`: a change to the format is made in both, with a new `format` number.
  Since M29 a second template, of the decoders whose queries and keys are rotated (`crates/tensor/model/src/rotary.rs`,
  `SPEC-0004`'s integers), is chosen by the description's semantics; GPT-2's template is not changed for it. Since
  M30 the same template has a second form, Llama 3's (`SPEC-0005`'s integers, `Sizes.form`), chosen the same way;
  Gemma 3's proofs are not changed for it. A weights file above 2^30 bytes has its `R`'s values read from the mapped
  file in a request (`R_VALUES` chooses otherwise), and the proof is the same bytes either way.
- Since M24 the whole request's guest takes the feature `bump` of `sp1-zkvm` (an allocator that never frees), and
  its verifier batches with its own copy of the batching (`crates/tensor/model/src/verify.rs`, `KEPT`); the slice's
  and the block's guests keep SP1's default allocator and `crates/tensor/verify`'s batching, and their programs are
  those of M15's and M17's records. A change to the batching of `crates/tensor/verify` is made in the copy too.
- Build B's claim (`SPEC-0001`, section 10) is written in `crates/tensor/model/src/claim.rs`, and `crates/claim` is
  not changed for it: the test of `crates/tensor/model-prove` holds its bytes to `crates/claim`'s, field by field.
- `cargo test` in the top-level workspace runs with overflow checks; `(cd crates/sp1 && cargo test --release)` runs
  the guests on synthetic models; `(cd crates/verifier && cargo test --release)` and the same for
  `crates/verifier-gemma3` and `crates/tensor-model-verifier`, whose test of M27's proof runs with `-- --ignored`
  where the proof is (`tests/real.rs`).
- `scripts/verify-release.sh`, at the tag `v0.1.0` (removed from `main` on 14 Dec 2026), verifies the two proofs of
  `v0.1.0`. `scripts/verify-release-b.sh`, at the tag `v0.2.0`,
  verifies M34's proof, the asset of that release, with GPT-2 124M's description, and refuses nine changed cases;
  since M37 the verifier of `main` refuses that proof as another program's. M27's proof, which the script named
  until 13 Dec 2026, verifies at commit `a7ec9be` with that commit's script.
- Python runs as `convert/.venv/bin/python -I -m intgpt2.<module>` from the repository root, in the environment that
  `scripts/m1-setup.sh` makes from `convert/uv.lock`. A script that pipes into `tail` or `grep` sets `pipefail`.
