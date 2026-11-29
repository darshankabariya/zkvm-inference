# zkvm-inference: rules for AI coding sessions

Read `README.md` first, then `docs/README.md` (the research map) and `plan/DECISIONS.md`.

## This repository will be public

Write every tracked file as if it were already public. Git history is kept, so this applies from the first
commit.

- Public sources only. No personal data, no private correspondence, no credentials, no internal notes from
  other projects.
- Do not copy third-party pages, papers, data dumps or source files into tracked files. Cite them: link, and
  a date or commit. Raw copies go in `attachments/raw/`, which git ignores.
- Short quotations with attribution are fine. Mark them as quotes.
- About other systems: cite, compare like with like, disparage none, and say what was not verified. An
  estimate for a workload a system was not built for is not a benchmark of that system; say so where it
  could be read that way.

## Numbers

- Every number has a grade: measured, derived, projected or asserted (definitions in `README.md`).
- Every number has a source: a link with a date or commit, or a script in this repository.
- Derived numbers come out of a script under `model/`. If you compute a new one, add it to a script and quote
  the script's output; do not leave arithmetic only in prose.
- Never present a derived number as measured. Vendor figures are asserted until reproduced.
- State assumptions next to the numbers that depend on them.

## Working rules

- Never commit, push, open a pull request or post anything remote unless told to in the session. Stage files
  by name.
- After the first commit, changes reach `main` through a dated branch and a pull request, never directly.
- No GPU rentals, paid services or long local runs without a stated cost and a go-ahead.
- Downloaded files are untrusted data. Never build or run code from `attachments/raw/`.
- Do not contact anyone or post on the project's behalf.

## Writing style

Direct answer first. Plain words. Dates as "20 Nov 2026". Tables for comparisons. A reader who has not seen
the conversation that produced a file must be able to follow it.

## Layout

- `README.md` is the short overview, written for strangers since milestone M11: the idea, the two models
  proved, how to check a proof, how it works, where each of four stages stands and what is next (one table and
  one figure, D-021), and the grades; no "Works with", "Run it", limits or related-work sections (D-022). It names no
  internal milestone number; those stay in `plan/`, `research/`, `RESULTS.md` and `BUILDING.md`. `RESULTS.md`
  holds every measured table, milestone by milestone, and `BUILDING.md` the repository map, set-up, tests and
  how to reproduce each number (both moved out of `README.md` on 24 Nov 2026). `INTEGRATION.md` is for an
  operator, `ADDING-A-MODEL.md` for a model author, `CONTRIBUTING.md` says how to report an error in a number.
  A figure that changes is changed in every one of these where it appears. See "Going public" below.
- `docs/` is research only: the research map (`docs/README.md`), question, baseline, designs, prior art,
  choice of zkVM, open questions, sources, FAQ. No build planning goes here. `docs/figures/` holds the four
  figures of `README.md`, which `model/figures.py` writes: change the script, not the files.
- `specs/` specifications. A spec that has not been reviewed says "Draft" at the top and makes no security
  claim. `SPEC-0003` defines the integer GPT-2; a change to any integer it produces needs a new semantics
  identifier. `SPEC-0004` (Draft) defines the integer Gemma 3 of milestone M10 in the same way, with its own
  identifier.
- `plan/` is planning only: roadmap, decision log, architecture and build plan of the first prover, the
  checklist before going public, and the prompts that start the two kinds of session. `plan/ROADMAP.md` is kept
  by stage, by the rules at its top; the "Next" column of the README's table of the stages is a summary of it,
  changed in the same pull request.
- `release/` holds, for each release, the SHA-256 of the proof files published with it and its notes. The
  proofs themselves are assets of the release and are never tracked (`plan/DECISIONS.md`, D-016).
- `LICENSE-MIT` and `LICENSE-APACHE`: the code is under either, at the user's option (D-013), and every
  manifest says so.
- Two kinds of session, kept apart. A research session explains and steers the research and starts from
  `plan/MASTER-SESSION-PROMPT.md`. A build session implements one milestone and starts from
  `plan/BUILD-SESSION-PROMPT.md`. If a session of one kind is asked for the other kind of work, say so.
- `model/` the cost model. `model.py` is the baseline; `designs.py` holds the design estimates; `m0_sp1.py`
  derives figures from the recorded M0 run; `m1_products.py` derives the matrix products, the size of
  the weights file and the bounds of the values inside the forward pass (SPEC-0003, sections 7 and 9)
  from the specification; `m1_runs.py` derives figures from the recorded M1 run; `m2_guest.py` derives
  figures from the recorded M2 run of the plain guest; `m3_checked.py` derives figures from the recorded
  M3 runs of the checked guest and hands their rates to `designs.py`; `m3_bounds.py` derives the bounds
  of the sums inside the check (SPEC-0002, section 7); `guest_loops.py` prints the inner loops of the
  built guest, and with `--sections` where its code lies; `m4_tamper.py` derives figures from the
  recorded tamper cases of M4; `m5_proof.py` derives figures from recorded proofs (M5, M6, M8, the proof
  of 64 + 64 tokens after M8 and M9) and projects only from a proof of GPT-2 124M made on a GPU, and with `--m8` sets
  the proofs of the program of M7 beside those of M3; since M9 it prints every proof with the configuration of
  its run, with `--m9` beside the proofs of M8, and with `--permits` the GPU permit of SP1's server from the
  lines at level debug of a proof's output; `serving.py` derives the time to serve GPT-2 124M from the
  recorded serving run, and the multiple of serving cost of each proof, with `--proofs` of the proofs of another
  record, and with `--design1` the projection of design 1 on the full request at the rates of the proofs of M6
  and M8; `m7_guest.py` derives the cycles
  and prover gas of every step of milestone M7 from its recorded runs; `m10_gemma3.py` derives the products,
  hints, weights file and bounds of the integer Gemma 3 from SPEC-0004, and with `--runs` and `--tamper` the
  figures of its recorded runs beside GPT-2's; `m10_touched.py` derives the table of what milestone M10 touched
  from `git diff --numstat`, by default up to the commit that merged M10; `m12_stage2.py` derives the figures of
  milestone M12 from its record: one request against several in one run, the part of a run that does not grow
  with its requests, where the cycles go, with `--touched` what M12 touched, and with `--proofs`, through
  `m12_proofs.py`, the proofs of its part B from the machine's log in the record (the control, the two GPU
  servers, the batches, the full requests with their own serving runs), and with `--proofs
  research/runs/M12-full-requests.md` those of the machines after it, each by its heading; `m13_precompile.py`
  derives the figures of milestone M13 from SP1's source as read (with `--sp1 DIR` it also counts SP1's key files)
  and from its record: the variant with the 256-bit multiply-add beside the programs of M12, what the loops of the
  check cost, and the projection for a dedicated inner-product table; `public.py` derives the figures that
  `README.md` and `INTEGRATION.md` state, each from a record, and with `--check` requires them to stand there
  as printed; `figures.py` draws the four figures of `README.md` from those. A count or a rate that one script
  has is imported by the others, not copied.
- `research/log.md` what was done and found, newest last. `research/evidence/` quotes from primary sources.
  `research/runs/` one transcript per milestone exit test, `serving-time.md` for the serving run of
  GPT-2 124M, and `M8-64x64.md` for the proof of 64 + 64 tokens made after milestone M8: date, machine,
  versions, commands, output. `M9-exit-test.md` holds the runs of milestone M9 on two machines, and `M10-exit-test.md` those of the second
  architecture: part A on the laptop, part B on a rented machine, the serving run of Gemma 3 270M included.
  `M12-exit-test.md` holds milestone M12: part A on the laptop, part B on one rented machine, both serving runs
  on that machine included. `M12-full-requests.md` holds what two further machines made after it, each under a
  heading `## Machine N: `: the second a control only, the third the control and both full requests with SP1's
  released GPU server. `M13-exit-test.md` holds milestone M13: the baseline, the reading of SP1's source, the runs
  of the variant in SP1's executor, the projection.
- `scripts/` `test-all.sh` runs every test in the repository; each milestone adds its tests to it.
  `m0-exit-test.sh`, `m1-exit-test.sh`, `m2-exit-test.sh`, `m3-exit-test.sh`, `m4-exit-test.sh`,
  `m5-exit-test.sh` (part A of M5), `m7-exit-test.sh` and `m10-exit-test.sh` (part A of M10) are the exit
  tests of the milestones; since M7 those of M2 to M5 run the program of M7. `m7-runs.sh` and `m7-keccak.sh` made the runs of M7, and
  `m7-runs.sh 64x64` the run of 64 + 64 tokens after M8. `m1-setup.sh` makes the Python environment, downloads
  GPT-2 124M and converts it; `m10-setup.sh` does the same for Gemma 3 270M. `m5-guard.sh` runs a command with
  a limit on time and memory; `m5-bundle.sh`, `m5-gpu-setup.sh` and `m5-gpu-run.sh` are for the rented
  GPU machine, and since M9 `m5-gpu-run.sh` takes the settings of a run (`--env`, `--cpus`); `m9-gpu-runs.sh`
  made the runs of M9 there, one configuration after another; `m5-gpu-verify.sh` verifies here a proof that
  was copied off it. Since M10 these scripts take `--model gemma3`; `m10-gpu-runs.sh` made the runs of M10
  there, and `serve-gemma3.py` with `serve-gemma3-gpu.sh` its serving run. `verify-release.sh` verifies the two
  proofs published with a release. For milestone M12: `m12-runs.sh` (the executor runs), `m12-exit-test.sh`
  (part A), and `m12-bundle.sh`, `m12-gpu-server-build.sh` and `m12-gpu-all.sh` (part B: the one script that the
  rented machine runs), and `m12-verify.sh`, which verifies here every proof of that machine's archive.
  For milestone M13: `m13-runs.sh`, which builds the variant of both guests with the 256-bit multiply-add and its
  self-test, runs them and the recorded programs in SP1's executor, and builds the recorded programs again.
  `m0-extra-runs.sh`, `m2-extra-runs.sh` and `m3-extra-runs.sh` make further runs beside an exit test.
  `env.sh` finds the tools and scrubs machine paths from output. A script that pipes a command into
  `tail` or `grep` sets `pipefail`.
- `patches/` holds the patch to SP1's GPU server of milestone M12, item 1. It is applied on a rented machine
  only; nothing in the repository is built from it. See "Stage 2 complete" below.
- `spike/m0/` the toolchain spike of milestone M0: SP1 guest and host programs, its own Cargo workspaces.
  Throwaway; later milestones must not depend on it. See the section below.
- `convert/` Python side of the integer GPT-2 (milestone M1): converter, NumPy reference, float reference,
  fidelity report; since M3 also a Python oracle of the check; since M10 the same for the integer Gemma 3 in
  `convert/intgpt2/gemma3/`. `crates/` the prover's Rust code: `model`, `gemma3` (since M10), `claim`, `check`
  and `host` in the workspace of the top-level `Cargo.toml` and `Cargo.lock`; `guest`, `guest-gemma3`, `sp1`,
  `verifier` and `verifier-gemma3` each a workspace of its own. `tests/` data shared by their tests, and in
  `tests/m5/` the tests of the scripts of M5. See the sections below.
- `out/` what the converter and the exit tests write. Ignored by git, like `attachments/raw/`, where the
  downloaded files of GPT-2 and of Gemma 3 go.
- Since milestone M10 there are two guest programs, one per architecture, each with its own file, key and
  verifier build ("A second architecture" below). What follows in this item is about the first, the integer GPT-2.
- There is a guest program with two modes: plain (milestone M2) and checked (milestone M3), in which
  every matrix product is a hint checked by a random projection, and there are tamper tests for mode
  checked (milestone M4). Since milestone M5 there is a command that proves mode checked and a verifier.
  Proved: a run on a synthetic model, on a CPU (part A), and GPT-2 124M on the requests of 16 + 16 and
  64 + 64 tokens, once each, on a rented GPU machine (part B); and, at milestone M6, the full request of
  512 + 512 tokens, once, on a rented GPU machine of the same kind. M6 changed no code of the prover.
  Milestone M7 made the guest cheaper, a new program with a new key: the digests of the hints and of the
  logits by SP1's Poseidon2 (D-011), and the code outside the products tuned. Those proofs were of the
  program of M3, and the verifier of M7 refuses them. Milestone M8 proved the program of M7 on the requests of
  16 + 16 and 512 + 512 tokens, once each, on a rented GPU machine of the same kind, with the CPU use sampled
  beside the GPU; after it, on the owner's go-ahead, the request of 64 + 64 tokens too, once, on a machine of
  the same kind.

## spike/m0 (milestone M0)

Description of the code that arrived with milestone M0. Its README is `spike/m0/README.md`.

- What it is: three SP1 guest programs (`guest/`), a host command `m0` with integration tests (`host/`), and
  a small field-arithmetic library shared by both (`field/`). It runs in SP1's local executor only.
- Versions: SP1 crates pinned with `=6.10.0`; toolchain installed with `sp1up --version v6.10.0`
  (commit `d83ed91`). The SP1 API it uses was read in the source at that tag.
- Two Cargo workspaces: `guest/` patches `sha2` to reach SP1's SHA-256 precompiles, and the host's unpatched
  `sha2` is the native reference for the hash check.
- Every value a guest commits is checked on the host against a native computation.
- Tests: `scripts/test-all.sh` (add `--quick` to skip the full-size runs); `scripts/m0-exit-test.sh` alone.
- Figures: measured values are recorded in `research/runs/M0-exit-test.md`; `model/m0_sp1.py` derives the
  rest from that file. The scripts replace this machine's paths in their output (`scrub` in
  `scripts/env.sh`).

## convert/, crates/, tests/ (milestone M1)

The integer GPT-2. Its definition is `specs/SPEC-0003-integer-gpt2.md`; READMEs are in `convert/`,
`crates/` and `tests/`.

- What it is: `convert/intgpt2/` (Python) turns the published GPT-2 124M weights into an integer weights
  file and holds the NumPy reference of the forward pass (`forward.py`), the float reference in PyTorch
  and the fidelity report. `crates/model` is the same forward pass in Rust: `no_std` with `alloc`, no
  floating point, no dependencies, the configuration read from the weights file. `crates/host` is the
  native command `intgpt2`.
- Three implementations must give the same integers: `forward.py`, `crates/model`, and for small models
  `refint.py` (plain Python integers). Change the specification first, then all of them, then the
  generators of `tests/vectors/` and `tests/fixtures/`. A change to any integer needs a new semantics
  identifier.
- No floating point in `crates/model` or in `forward.py`. Floating point is allowed in the converter
  only, and whatever it computes ends up as integers in the weights file.
- Every matrix product goes through the trait `Products` (`crates/model/src/product.rs`). Do not multiply
  matrices anywhere else: the checked guest replaces that trait's implementation.
- The model commitment is computed in one place per language on the host (`commitment` in
  `crates/host/src/lib.rs` and in `convert/intgpt2/weights.py`), and once more inside the guest (`main`
  of `crates/guest/src/main.rs`). It is SHA-256 of the weights file (`plan/DECISIONS.md`, D-009).
- Never tracked: GPT-2's weights or vocabulary files, the integer weights file, the float reference's
  output. The prompts (`tests/prompts/`) and the calibration text (`convert/calibration/`) were written
  for this repository; add no third-party text to them. Changing the prompts changes the fidelity
  figure; changing the calibration text changes the weights file.
- Python runs as `convert/.venv/bin/python -I -m intgpt2.<module>` from the repository root. The
  environment is made by `scripts/m1-setup.sh` from `convert/uv.lock`.
- Tests: `scripts/test-all.sh` (`--quick` skips what needs the downloaded model); `scripts/m1-exit-test.sh`
  alone. `cargo test` runs with overflow checks and is part of the suite for that reason.
- Figures: measured values are recorded in `research/runs/M1-exit-test.md`; `model/m1_runs.py` and
  `model/m1_products.py` derive the rest.

## crates/claim, crates/guest, crates/sp1 (milestone M2)

The plain guest: the integer forward pass run as ordinary code inside SP1 (design 1), and what runs it.
The README is `crates/README.md`.

- What it is: `crates/guest` is the SP1 program. It reads a claim and the weights file, requires the
  SHA-256 of the file to be the commitment, runs the forward pass of `crates/model` over the prompt
  followed by the reply, requires every reply token to be the top token of the logits before it, and
  commits the claim. `crates/claim` is the claim as bytes, shared by guest and host. `crates/sp1` builds
  the guest, runs it in SP1's local executor and compares what it commits with the native reference in
  `crates/host`. Nothing is proved by that; the command that proves is in the section on milestone M5.
- Four Cargo workspaces. The top-level one (`model`, `claim`, `host`, and since M3 `check`) must need
  nothing of SP1 and build in seconds. `crates/guest` patches `sha2` to reach SP1's SHA-256 precompiles;
  the host's `sha2` stays unpatched and computes the native values. `crates/sp1` holds everything that
  needs the SP1 SDK. `crates/verifier`, since M5, needs SP1's verifier crate and no SDK. Do not merge them.
- Versions: SP1 crates pinned with `=6.10.0`, as in `spike/m0`; nothing depends on `spike/m0`. Read the
  SP1 source at that tag before using a part of its API, and note what was read in
  `research/evidence/sp1-findings.md`.
- The guest's only model code is `crates/model`. Its mode (plain or checked) chooses the implementation
  of the trait `Products`, and with it what the guest reads, and nothing else of the forward pass. Mode
  checked is described in the next section.
- Every value the guest commits is checked on the host against the native forward pass. The digest of
  the logits that the guest commits after the claim is a test aid, not part of the claim of SPEC-0001;
  say so wherever it is mentioned. Since milestone M7 it is SP1's Poseidon2 digest of the logits, which
  `crates/sp1` computes natively; the records name the logits by their SHA-256, which the commands print
  beside it. The same holds for the digest of the hints that the guest writes on its standard error.
- The guest stops with a panic on anything it must not accept; a test in `crates/sp1/tests` covers each
  such case. Add the test with the case.
- The guest program must be the same file in every checkout, because cycle counts and prover gas are
  figures of one program: `crates/guest` reaches `model`, `claim` and `check` through three symbolic
  links in its own folder (do not replace them by `../` paths), `crates/sp1/build.rs` has the compiler
  write fixed names for the folders of the machine, `crates/sp1/tests/program.rs` holds the build to
  that, and `intgpt2-sp1 program` prints the `PROGRAM` line, the size and SHA-256 of the guest's file,
  which every transcript records. A change under `crates/guest`, `crates/model`, `crates/claim` or
  `crates/check` changes the program, even a moved line: record the runs again with their scripts.
- Cycle figures come from SP1's cycle tracker (feature `profiling` of `sp1-sdk`): the guest marks
  regions, `intgpt2-sp1` prints them as `REGION` lines, `model/m2_guest.py` derives the rest. A new
  region needs a line in `crates/README.md` and in that script.
- Tests: `scripts/test-all.sh` (`--quick` skips the run on GPT-2 124M); `scripts/m2-exit-test.sh` alone;
  `(cd crates/sp1 && cargo test --release)` for the guest on the synthetic models.
- Figures: measured values are recorded in `research/runs/M2-exit-test.md`; `model/m2_guest.py` derives
  the rest. The full request of 512 + 512 tokens is not run in mode plain: it is over the two-hour limit.

## crates/check and mode checked (milestone M3)

The checked guest: design 2. The guest computes no matrix product; the host computes each one natively
and hands the results over as hints, and the guest checks every hint by a random projection. The
definition is `specs/SPEC-0002-checked-matmul.md` (Draft); the README is `crates/README.md`.

- What it is: `crates/check` holds the field arithmetic (2^61 - 1, two challenge vectors per check), the
  seed and the challenges, the three checks, `Checked` (the implementation of `Products` that takes each
  result from the hints and checks it), the calls of the forward pass for a request, and `Recording`
  (the witness side). `crates/host` has the command `witness`; `crates/sp1` runs the guest with
  `--mode checked` and has the command `check` (a command of `crates/host` until M7).
  `crates/model/src/forward.rs` does not know which mode runs.
- No security claim, anywhere, about the check: SPEC-0002 is a draft, its section 9 is a sketch, and no
  document may say that the check is sound or secure or give a security level. The tests show that
  honest hints pass and that the changed hints they try are rejected, nothing more.
- Three implementations must agree: `crates/check` in the guest, the same crate natively
  (`intgpt2-sp1 check`), and for small models `convert/intgpt2/checkref.py` (plain Python integers).
  Change SPEC-0002 first, then all of them, then the generator of `tests/vectors/check.txt` and
  `tests/fixtures/*.hints.txt` (`convert/intgpt2/checkvec.py`).
- The order of the hints follows from the calls of the forward pass, which are fixed in one place,
  `intgpt2_check::calls`; the guest, the witness and the native check all take them from there.
- The guest hashes all hints before it derives any challenge. Keep that order.
- Every accumulation in `crates/check` needs a bound; `model/m3_bounds.py` prints them. A new sum gets
  its line there.
- SHA-256 for the seed and the challenges is decided (`plan/DECISIONS.md`, D-009, which settled P-8). The
  hash is called in one module, `crates/check/src/challenge.rs`. The digest of the hints is SP1's
  Poseidon2 since milestone M7 (D-011, whose condition M7 measured: 23.54 % less gas on the full request,
  derived): its sponge is defined in the same module (`challenge::digest`), and its permutation, as the plan
  of M7 has it, comes in through the trait `Sponge`: SP1's precompile in the guest and SP1's own crate
  natively in `crates/sp1/src/digest.rs`, the two places that call it. No constant of the permutation is
  written down in this repository. The model commitment stays SHA-256.
- The top-level workspace cannot compute that digest, so its code takes it as a `ValuesDigest`, and the
  native runs that must derive the guest's own seed run from `crates/sp1` (`intgpt2-sp1 check`,
  `tamper --native`, `sweep`). The tests of the top-level workspace and the Python oracle read the digests
  of the synthetic requests from `tests/vectors/digests.txt`, which `intgpt2-sp1 digests` writes and
  `crates/sp1/tests/digest.rs` holds to the guest's precompile.
- The hints of GPT-2 124M are never tracked: they are results of its matrix products. They are written
  under `out/`.
- Tests: `scripts/test-all.sh` (`--quick` skips the run on GPT-2 124M); `scripts/m3-exit-test.sh` alone;
  `cargo test -p intgpt2-check` and `(cd crates/sp1 && cargo test --release)`. The tamper tests are
  the next section.
- Figures: measured values are recorded in `research/runs/M3-exit-test.md`; `model/m3_checked.py`
  derives the rest, and `model/designs.py` reads its rates from there. One multiply-accumulate of the
  check means one term of a sum with both challenges; say so where a figure per multiply-accumulate is
  quoted.

## Tamper tests (milestone M4)

From a request the guest accepts in mode checked, one thing is changed, a weight, a prompt token, a
reply token or a hint, and the guest must stop for the reason the change implies. Host side only: the
guest program was the one of milestone M3, and since milestone M7 the cases run the program of M7. The
README is `crates/README.md`, "Tamper tests".

- What it is: `crates/host/src/tamper.rs` holds the order of the hints written out from SPEC-0002,
  section 8 (`Layout`), the reasons a run must stop (`Reason`), the cases (`Base::cases`), the native
  run of the guest's steps (`native`) and the sweep over changed hints; the commands that run them are
  `intgpt2-sp1 tamper --native` and `intgpt2-sp1 sweep` (`intgpt2 tamper` and `intgpt2 sweep` until
  milestone M7). `crates/sp1/src/tamper.rs` runs the cases through the guest; the command
  `intgpt2-sp1 tamper`.
- No security claim. A case that passes shows that this change was refused, and nothing about changes
  that were not tried. Say so wherever a count of cases or of rejected hints is quoted.
- A case must ask for the reason, not only for a failure: exit code 1, no public values, and the
  panic's source file and message, word for word (`stop_faults`). Keep the test that shows a stop for
  another reason failing (`a_stop_for_another_reason_does_not_pass`). The messages are those of
  `crates/guest/src/main.rs` and `crates/check/src/checked.rs`; `Reason::guest_message` repeats them,
  so a reworded message there fails the tests on purpose.
- The expected check of a changed hint comes from `Layout`, which is written from the specification
  and not from the forward pass or from `crates/check`. Keep it independent; a test compares the two.
- Run the guest with gas estimation on when the exit code matters: SP1 6.10.0 reports no exit code
  without it (`Run::exit_code`; `research/evidence/sp1-findings.md`, section H11).
- The guest must not change for a tamper test. If a test shows that the guest accepts something it
  must not accept, that is a finding: write the failing test first, then correct the guest, record the
  runs of M3 again and update every document that quotes a changed figure.
- A failed check ends with a panic, exit code 1 (`plan/DECISIONS.md`, D-010, which settled P-9;
  `specs/SPEC-0002`, section 14). Changing it is the owner's decision; do not change the guest for it in
  a build session.
- Nothing of GPT-2 124M is tracked for these tests: the changed inputs are made in memory from the
  tracked request and the weights file. The seed of every sample is in the code and in the output.
- Tests: `scripts/test-all.sh` (`--quick` runs the cases on the synthetic models, natively and in the
  guest, and skips GPT-2 124M); `scripts/m4-exit-test.sh` alone; `cargo test -p intgpt2-host --test
  tamper` and `(cd crates/sp1 && cargo test --release --test tamper)`.
- Figures: measured values are recorded in `research/runs/M4-exit-test.md`; `model/m4_tamper.py` derives
  the rest.

## Proving and crates/verifier (milestone M5)

The command that proves the guest in mode checked, and the verifier that has no weights, no hints and no
prover. Part A, done on this machine at no cost, proved a synthetic model with SP1's CPU prover; part B,
on the rented GPU machine on 22 Nov 2026, proved the request of 16 + 16 tokens on GPT-2 124M with SP1's
CUDA prover, and after it the request of 64 + 64; milestone M6, on 23 Nov 2026, proved the request of
512 + 512 with the same program and scripts. `scripts/m5-gpu-verify.sh` verified those proofs here, with
the verifier of that program; since milestone M7 the verifier is that of the program of M7, which refuses
them for their key (measured: `research/runs/M7-exit-test.md`, section 4), so they verify at the commits of
their records. The README is `crates/README.md`, "Proving and verifying".

- What it is: `crates/sp1/src/prove.rs` and the commands `prove`, `prove-elf` and `vkey` of
  `intgpt2-sp1`; `crates/verifier` (`intgpt2-verify`), a workspace of its own that depends on SP1's crate
  `sp1-verifier` and must not depend on the SP1 SDK, on `crates/host` (except its tests) or on protoc.
- No security claim, anywhere. `VERIFIED` means that SP1's verifier accepts the proof for the recorded
  program and that the public values are the claim. A refusal in a test shows that this change was
  refused. A CPU proof of a synthetic model says nothing about GPT-2 and predicts no GPU: say so wherever
  one of its figures is quoted.
- A mock proof is no proof. SP1's mock client accepts every one, so a mock may only be used to try a
  command or as something the verifier must refuse, and the place says so.
- The program: `crates/verifier/program.txt` holds the SHA-256 of the guest's file and the hash of its
  verifying key. It is printed by `intgpt2-sp1 vkey`; a test in `crates/sp1/tests/program.rs` requires the
  two to agree. A changed guest needs its runs recorded again first. `prove` refuses another guest unless
  `--any-program` is given, which is for tests, as `--unchecked` is.
- The verifier reads the program key, the exit code and the digest of the public values out of the proof
  only to name a reason; SP1's verifier has the last word. The feature `experimental` of SP1's crates
  stays off: with it a run with a non-zero exit code is accepted.
- A proof is not tracked. `scripts/m5-exit-test.sh` makes the proofs in `out/m5` and runs the tests that
  need them (`crates/verifier/tests/real.rs`, ignored by a plain `cargo test`). The proofs of part B and
  of milestone M6 are kept outside git.
- A proof on a laptop runs under `scripts/m5-guard.sh`, with one SP1 worker of each kind (the variables
  are in `scripts/m5-exit-test.sh`).
- Scripts for the GPU machine: nothing in them contacts the provider, and none of them names a provider, a
  host, a key, an account or a price. Milestone M5 adds no host, key, account, price or offer to any
  document. Since milestone M11 no tracked file names the rental provider, and none holds a dollar figure
  computed from rental prices (`plan/DECISIONS.md`, D-014). The commits before M11 still hold both. What only the
  GPU machine can try and was not tried there is marked as not tried. Made-up
  lines for tests lie in `tests/m5/` and say in their first line that they are made up.
- Decisions D-009 (SHA-256) and D-010 (a panic, exit code 1), which settled P-8 and P-9 on 23 Nov 2026,
  keep the choices that parts A and B of M5 and milestone M6 were made with. Changing either changes the
  program, its key, every proof and the records. It is the owner's decision. D-011 (24 Nov 2026) is such a
  decision: milestone M7 changes the program, and M8 proves it again (`plan/BUILD-PLAN.md`).
- Tests: `scripts/test-all.sh` (`--quick` makes no proof); `scripts/m5-exit-test.sh` alone, on a clean
  tree; `(cd crates/verifier && cargo test --release)`; `python3 -I tests/m5/test_scripts.py`;
  `python3 -I tests/serving/test_serving.py`.
- Figures: measured values are recorded in `research/runs/M5-exit-test.md`, those of the proof of
  512 + 512 tokens in `research/runs/M6-exit-test.md`, and those of the proofs of the program of M7 in
  `research/runs/M8-exit-test.md` and, for 64 + 64 tokens, `research/runs/M8-64x64.md`; `model/m5_proof.py`
  derives the rest. The time to
  serve GPT-2 124M, measured after M6 with vLLM on the same model of card, is recorded in
  `research/runs/serving-time.md`; `model/serving.py` derives the multiples from it and the proving times.
  The serving scripts are `scripts/serve-gpt2.py`, the file that ran, and `scripts/serve-gpt2-gpu.sh`.

## A cheaper guest (milestone M7)

Three changes to the guest, each in its own commit and each measured in SP1's executor on the requests of
16 + 16 and 512 + 512 tokens: the digest of the hints by SP1's Poseidon2 (D-011), the digest of the logits by
the same sponge, and the code outside the products tuned without changing an integer. The record is
`research/runs/M7-exit-test.md`; the plan is `plan/BUILD-PLAN.md`, "Milestones M7 and M8".

- What it is: `crates/check/src/challenge.rs` (the sponge and the traits `Sponge` and `ValuesDigest`),
  `crates/sp1/src/digest.rs` (the permutation natively, the vectors of `tests/vectors/digests.txt`), the
  guest's `Precompile` and its line `hints digest` on standard error, and in `crates/model` the fused passes
  of `prim::attention_row`, `prim::quantise_with_max` and `prim::layer_norm`.
- `scripts/m7-runs.sh` measures a program on both requests, with its `PROGRAM` line (and, given `64x64`, on the
  request of 64 + 64 tokens, for its proof after milestone M8); `scripts/m7-keccak.sh`
  measured the Keccak-256 variant, which the feature `hints-keccak` of `crates/guest` builds when
  `INTGPT2_GUEST_FEATURES` names it (`crates/sp1/build.rs`). That variant is never the recorded program.
  `scripts/m7-exit-test.sh` is the exit test; `model/m7_guest.py` derives the table of every step from
  the record, by its headings `### Step NAME:`.
- The integer model did not change: the native logits of both requests keep the SHA-256 of the record of
  M3. A change of the code outside the products must keep it so; the exit test of M7 compares it.
- No security claim, for the check or for either digest; SPEC-0002 stays Draft.

## The program of M7 on a GPU (milestone M8)

Two proofs of the program of M7, of 16 + 16 and of 512 + 512 tokens, made on a rented GPU machine with the
scripts of M5, and what the GPU waited for as far as the samples show it. The record is
`research/runs/M8-exit-test.md`; the plan is `plan/BUILD-PLAN.md`, "Milestones M7 and M8".

- What it is: `scripts/m5-gpu-run.sh` samples the CPU use from `/proc` beside the GPU (three more columns in its
  tables of samples, and a line `CPU` per proof) and runs with `--log`, which adds SP1's own lines; in
  `model/m5_proof.py`, `--against` and `--m8` (each proof beside the proof of the same request by the program
  of M3, SP1's lines with the seconds between them, the throttling of the container); `model/serving.py
  --proofs`. Their tests are in `tests/m5` and `tests/serving`, on made-up input that says so; those of the proof
  of 64 + 64 tokens after M8 read its record and that of M8.
- The readings of the container's cgroup files in the record were made by commands of the session on the
  machine, not by a script of the repository; the record says so where it quotes them.
- What the GPU waited for is not established by the files of M8. In the samples with the GPU at 0 %, SP1's GPU
  server had been working on the CPUs, but whether the GPU waited for that work, for copies between the machine's
  memory and the card's, or for something else, the samples cannot tell: SP1 prints nothing during the proof at the
  level info. Milestone M9 raised the server's log for the targets that time its permit; its record says what that
  showed.
  The server's source is not among SP1's crates in cargo's registry, but it is in SP1's repository, under
  `sp1-gpu/` (the package `sp1-gpu-server`); milestone M9 read it at the release commit `d83ed91`
  (`research/evidence/sp1-findings.md`, section H15). Whether the prebuilt server that `scripts/m5-gpu-setup.sh`
  fetches was built from that source is not established. Say nothing about what the server does without citing
  that source with file and line, or a log of a run.
- After M8, on the owner's go-ahead of 24 Nov 2026, the program of M7 proved the request of 64 + 64 tokens
  (`tests/requests/gpt2-64x64.txt`, the request that milestone M5 proved with the program of M3) with the same
  scripts, on a machine of the same kind: `research/runs/M8-64x64.md`. Its cycles and prover gas are those of
  `scripts/m7-runs.sh 64x64` in that record, which `model/m5_proof.py` reads.
- One proof of each request and program, each made on one machine. No security claim. The proofs are kept
  outside git, and nothing of the rental is in a tracked file.

## Feeding the GPU (milestone M9)

SP1's GPU server read in its source, and the program of M7 proved under several configurations of machine, CPU
count and SP1's settings on two rented machines with one NVIDIA L40S each: on machine 1, 16 + 16 tokens five times
(R1 to R5) and the full request once with the fastest configuration; on machine 2, the kind of machine of M8, R1
alone. The record is `research/runs/M9-exit-test.md`; the plan is `plan/BUILD-PLAN.md`, "Milestone M9".

- What it is: `research/evidence/sp1-findings.md`, section H15 (how the server starts, the settings it reads from
  its environment, which it inherits from the proving command, its one GPU permit, the log lines that time it);
  `scripts/m5-gpu-run.sh` with `--env`, `--cpus` (`taskset`), `--label` and `--skip-smallest`, and the container's
  counters in its samples; `scripts/m9-gpu-runs.sh`, which ran the configurations one after another on a machine;
  `model/m5_proof.py --m9` (the table of configurations) and `--permits` (the permit from the server's lines at
  level debug, which stay in each proof's `.prove.txt`, not in the log).
- No change to SP1, to the program or to `crates/verifier/program.txt`; a setting is an environment variable that
  SP1 reads. `SP1_WORKER_VERIFY_INTERMEDIATES=false` turns off SP1's own check of each shard proof: the final proof
  is still verified on the machine and here. A patch that the reading suggests is written down in H15, not made.
- What the GPU waited for, as far as the source and the logs show it: with SP1's defaults the GPU was idle mostly
  while no proof held the server's permit, that is while every core worker was on a step on the CPU; eight core
  workers kept the permit held 98.8 % of the proving time of 16 + 16 tokens (section 9 of the record). How much of
  the time inside the permit the card computed, and why machine 2 was slower per shard, are not established.
- One proof of each configuration: a ratio between two is of two runs, and the record says so where it quotes one.
  The machines differ in their CPUs, the quota of their containers, kernel, driver and the ECC of the card; say so
  wherever machine 1 and machine 2, or machine 1 and M8, are compared.
- The `.prove.txt` files of the machines (too large to track; compressed with `xz` for the copy) are not tracked; the
  record names them with their SHA-256. No security claim, and nothing of the
  rental in a tracked file.

## A second architecture (milestone M10)

The integer Gemma 3 of `specs/SPEC-0004-integer-gemma3.md` (Draft), run on Gemma 3 270M: a second guest
program, proved by the same SP1, the same `crates/check` and the same verifier code. The record is
`research/runs/M10-exit-test.md`; the plan is `plan/BUILD-PLAN.md`, "Milestone M10"; the README is
`crates/README.md`, "A second architecture".

- Proved, once each, on one rented L40S on 26 Nov 2026: 16 + 16 tokens in 1,387.265 s and the full request of
  512 + 512 tokens in 5,254.337 s (measured), both verified on the laptop by the second verifier with the ten
  changed cases refused. Served with vLLM on the same machine, the full request costs 1.20 x 10^5 times its serving
  cost, beside GPT-2's 8.02 x 10^4 (derived): another model, another program and another machine, so the two
  multiples are not a comparison of one thing changed.
- What it is: `crates/gemma3` (package `intgemma3-model`, semantics `intgemma3-v1`, weights magic `INTGEM3`),
  which uses the trait `Products`, the rounding, the tables and the arg-max rule of `crates/model`;
  `crates/guest-gemma3`, the second SP1 program, the steps of `crates/guest` with that model;
  `crates/verifier-gemma3`, the sources of `crates/verifier` by symbolic links, built with its own
  `program.txt`; `convert/intgpt2/gemma3/`, the Python side; `crates/host/src/arch.rs` and `arch_of` in
  `crates/sp1`, which choose the architecture by the magic of the weights file.
- **GPT-2's program must stay the same file.** `crates/sp1/tests/program.rs` and `tests/gemma3.rs` hold it to
  `crates/verifier/program.txt`. The compiler's output for the first guest depends on more than its own code:
  Gemma code inside `crates/model`, a function in `crates/check` that is not generic, or a second `impl` block
  there, each changed the file's SHA-256. So the second model is a crate of its own; what M10 added to
  `crates/check` (`hint_len_of`, `checked_with_shape`) is generic and appended, and what it added to
  `crates/model` (the struct `Shape` and the method `Config::shape`) is in a file of its own.
  Change nothing under `crates/model`, `crates/check`, `crates/claim` or `crates/guest` for the second
  architecture without running those two tests.
- Those additions to `crates/check` and `crates/model` are a finding against the claim under test in its strict
  form ("nothing in the check changes"): no line they had was changed, but the check took the sizes of the
  products from the first model's configuration. Say so wherever the claim is quoted; `model/m10_touched.py`
  prints the counts.
- Four implementations must give the same integers: `gemma3/forward.py` (NumPy), `crates/gemma3`, for small
  models `gemma3/refint.py`, and the guest. Change SPEC-0004 first, then all of them, then the generators of
  `tests/vectors/gemma3-*.txt` and `tests/fixtures/gemma3-synth-*`. A change to any integer needs a new
  semantics identifier. No floating point in `crates/gemma3` or in `gemma3/forward.py`.
- The order of the hints is that of the calls of the forward pass, as for GPT-2; `Layout::gemma3` in
  `crates/host/src/tamper.rs` writes it out from SPEC-0004, section 7.3, independently. In a block with a window
  the scores of the positions before the window are hinted and checked and then not used: keep it so, or the
  two kinds of block need two orders.
- The model's files. Gemma 3 270M is Google's, released under the Gemma Terms of Use, and its repository on
  Hugging Face is behind a form. `scripts/m10-setup.sh` takes the files from a copy without a form, on the
  owner's decision of 26 Nov 2026, and holds the weights and `tokenizer.model` to the SHA-256 that Hugging Face
  publishes for Google's repository, and `config.json`, made again, to its git blob id
  (`research/evidence/gemma3-findings.md`). Every fact about the model comes from those files or from
  transformers running, cited there; assert none from memory.
- Never tracked: the model's weights, tokenizer or configuration files, the integer weights file, its hints,
  the float reference's output, the proofs. Tracked: token ids of this repository's own texts, digests, and the
  greedy replies of the integer model. No access token of Hugging Face in any file, and none on a rented
  machine: the files for serving are copied there from the laptop.
- The symbolic links of `crates/guest-gemma3` and `crates/verifier-gemma3` (and of `crates/guest`) need a git
  that makes symbolic links; on Windows that is a setting. Milestone M11 must say so in `BUILDING.md`.
- No security claim, for the check, for either digest or for the proofs; SPEC-0002 and SPEC-0004 are drafts. One
  proof of each request, on one rented machine, another than any of M5 to M9: say so wherever a figure of this model
  stands beside GPT-2's. Nothing of the rental in a tracked file.
- The proofs were cut into 3.153 and 1.933 times the shards of GPT-2's for 2.169 and 1.784 times the prover gas
  (derived), and took 1.498 and 1.186 times what the gas alone suggests. `research/evidence/sp1-findings.md`, section H16, has what SP1's source says ends a shard and why
  the column-by-column pass of `Linear::new` over a matrix of 262,144 rows meets it; `model/m5_proof.py --chunks`
  prints the shards of a proof. Changing that pass changes both programs: the owner's decision.
- Tests: `scripts/test-all.sh` (`--quick` covers the second architecture on its synthetic models);
  `scripts/m10-exit-test.sh` alone, on a clean tree, after `scripts/m10-setup.sh`;
  `cargo test -p intgemma3-model`; `cargo test -p intgpt2-host --test gemma3`;
  `(cd crates/sp1 && cargo test --release --test gemma3)`; `(cd crates/verifier-gemma3 && cargo test --release)`;
  `convert/.venv/bin/python -I -m unittest discover -s convert/tests_download -p 'test_gemma3.py'`.
- Figures: measured values are recorded in `research/runs/M10-exit-test.md`; `model/m10_gemma3.py`,
  `model/m10_touched.py`, `model/m5_proof.py` and `model/serving.py` derive the rest.

## Going public (milestone M11)

The repository made ready for strangers: the README by stages, three guides, the licence, the rental
provider's name and the rental index taken out, and two proofs prepared for a release. Nothing was rented and
nothing was proved. The record is `research/runs/M11-exit-test.md`; the plan is `plan/BUILD-PLAN.md`, "Milestone
M11"; the checklist is `plan/PUBLIC-RELEASE-CHECKLIST.md`.

- **The README names no milestone number** (M0 to M11), and presents the work as four stages. A result of
  stage 3 or stage 4 is an estimate from a script under `model/`, or the README says "not estimated yet". Never
  "any model works today": two are built, and `ADDING-A-MODEL.md` says what a third takes.
- **The claim "a new model is a new program, not a new prover" is quoted only with what M10 found**: the check
  and the first model's crate gained lines, none changed (`python3 -I model/m10_touched.py`).
- **The README's numbers come from `model/public.py`**, and `python3 -I model/public.py --check` fails when one
  of them no longer stands in `README.md` or `INTEGRATION.md` as printed. Change the record or the script, then
  the documents.
- **The four figures are written by `model/figures.py`** (`--check` holds the tracked files to it): CSS
  animation only, no script, no external font or link, their own background for a light and a dark scheme,
  still under reduced motion. At most four. A number in a figure is one that the README states with its grade.
- **No rental provider is named in any tracked file, and no dollar figure is computed from a provider's
  prices** (D-014). Costs are GPU-hours. This covers quotations: summarise instead. History is not rewritten
  without the owner's decision; the pull request of M11 lists the commits that hold the name.
- **The proofs of a release are never tracked** (D-016). `release/v0.1.0/SHA256SUMS` and `NOTES.md` are; the
  owner creates the release. A change to a guest program makes `main`'s verifiers refuse an earlier release's
  proofs, which still verify at their tag.
- **Wherever a reader-facing document names Gemma 3 270M**, it says once that the model is Google's, released
  under the Gemma Terms of Use, with the link, and that whoever runs `scripts/m10-setup.sh` is bound by them. No
  logo, no wording that suggests endorsement. `scripts/m10-setup.sh` asks Google's repository first, with the
  login of whoever runs it, and falls back to the copy of M10; it never reads or prints a token.
- Never change the repository's visibility, description, topics or settings, and never create a release or a
  tag: those are the owner's.
- Tests: `scripts/test-all.sh` runs `model/public.py --check` and `model/figures.py --check` in its first step.

## Stage 2 complete (milestone M12)

Both guest programs changed at M12: the check passes over a weight matrix in another order (item 3), and one run
may hold several requests (item 2). The record is `research/runs/M12-exit-test.md`; the plan is
`plan/BUILD-PLAN.md`, "Milestone M12"; the README is `crates/README.md`, "Stage 2 complete".

- **The programs of M12 are new files with new keys.** The proofs of M9 and M10 are refused by these verifiers
  for their program and verify with the code of commit `69d6616`, the last of `main` before M12. Say so wherever
  those proofs are offered.
- **The pass over a weight matrix** is `intgpt2_check::field::pass`: block after block of 1,024 rows, two rows a
  step. It must give the values of `pass_by_columns`, the order until M12, which stays for the tests
  (`crates/check/src/field.rs`, `crates/host/tests/pass_orders.rs`, and the line `PASS-ORDERS` of `intgpt2-sp1
  check` on the real models). A change to the pass keeps those tests and the bound of `model/m3_bounds.py`.
- **A claim is a batch** (`crates/claim`, `Batch`): a version field first, then one or more requests. `Claim` is
  a batch of one, and everything written for one request goes through it. Do not add a second encoding: change
  the version.
- **What a batch shares, and what it does not** is SPEC-0002, section 10: one digest of all hints, one seed, the
  challenges; the pass over each weight matrix; not the running sums of the attention checks, which start again
  with each request (`Checked::begin`). The hints of a batch are those of its requests in order. Three
  implementations must agree, as for one request: `crates/check` in the guest, natively, and
  `convert/intgpt2/checkref.py` (`check_batch`, `seed_batch`).
- **The seed changed for every request at M12**, a single one too: its tag is `intgpt2-check-v3` and its message
  holds the number of requests. The plan of M12 listed the derivation of the challenges under what must not
  change; the record of M12 lists this for the owner. Do not write that M12 left the challenges as they were.
- **Whoever verifies one request of a batch needs every request of it**: the public values hold all prompts and
  replies. Say so wherever a batch across users is discussed.
- **A failed check names its request**: `Check { request: N, ... }`. `Reason::guest_message` repeats the guest's
  words, as before; the tamper cases of a batch are `BatchBase::cases` in `crates/host/src/tamper.rs`.
- **No security claim for either change.** That the sketch of SPEC-0002, section 9, carries over to challenges
  shared by several requests has not been argued. A batch states nothing about requests that are not in it
  (SPEC-0001, section 9).
- **A multiple of serving cost is of one request proved alone**, on the request of 512 + 512 tokens, unless the
  sentence says "per request of a batch". What the benchmark's documents say about proofs of several requests is
  `research/evidence/benchmark-batching.md`: read it before writing that the benchmark allows or forbids them.
- **The patch to SP1's GPU server** (`patches/sp1-gpu-server-v6.10.0-permit.patch`) changes when a shard asks for
  the GPU permit, and makes the number of pinned buffers of the core prover a setting. It is not SP1's code and
  Succinct Labs has not reviewed it. Any figure made with the patched server says so beside it, and says that the
  zkVM, its proof system and its verifier are SP1's own. No other change to SP1.
- **A run on a rented machine is one script there** (`scripts/m12-gpu-all.sh`): the laptop starts it and copies
  its archive; the machine never stops itself; nothing of the rental is in a tracked file.
- **Proved on 28 Nov 2026, once each, on one rented L40S** (part B): the control (the programs before M12, 16 + 16
  tokens: 567.112 s and 1,652.159 s, 1.328 and 1.191 times their times at M9 and M10), the programs of M12 on
  the same request (0.953 and 0.705 times the control), a batch of eight (4.883 and 4.708 times cheaper per
  request than one alone), and the full requests: 3,185.269 s for GPT-2 124M and 5,627.036 s for Gemma 3 270M,
  9.93 x 10^4 and 1.27 x 10^5 times the serving cost of the same machine (measured; derived). **That machine
  was slower than those of M9 and M10, and why is not established** (its quota of CPUs lies between theirs): never set a time of M12 beside one of M9 or M10 without the control's
  ratio, and never call that machine's multiples an improvement on 8.02 x 10^4 and 1.20 x 10^5; what improved
  is shown on the one machine.
- **The patched server showed no gain** (0.996 times the released one's time, of four proofs), and the machine's
  script went on with it: the batches and the full requests of part B are proofs made with the patched server.
  Say so beside each of their figures.
- **Proved again after the exit test, on 28 Nov 2026, with SP1's released GPU server on a faster machine**
  (`research/runs/M12-full-requests.md`, machine 3; machine 2 was given back after its control): the control in
  423.634 s and 1,278.247 s, 0.992 and 0.921 times its times at M9 and M10, and the full requests in 2,466.357 s
  and 4,340.115 s, 9.32 x 10^4 and 1.11 x 10^5 times the serving cost of that machine (measured; derived). At
  the control's ratio Gemma 3 270M's full request takes 0.896 times M10's time and GPT-2 124M's 1.000 times
  M9's (projected): **never write that M12 made GPT-2 124M's full request faster to prove**. That machine also
  serves faster, which is why GPT-2 124M's multiple there is above M9's: a faster machine does not lower a
  multiple by itself.
- **The release's files are those two proofs** (`release/v0.1.0/`), the newest of each model, made with SP1 as
  released. **The README's first table shows the proof with the lowest multiple of each model** (the owner's
  decision, `plan/DECISIONS.md`, D-018; `headline` in `model/public.py`): GPT-2 124M's of M9, 8.02 x 10^4, and
  Gemma 3 270M's 1.11 x 10^5. By the owner's instruction the README's first table carries no note on GPT-2 124M's
  row, and since D-021 the README lists no proof beyond each model's first and lowest: one sentence under its table
  of the stages says, without the number, that GPT-2 124M's best is of the program before M12, served on another
  machine, and that its newest proof shows no gain. Keep that sentence, and keep the full account in `RESULTS.md`,
  `INTEGRATION.md` and the records: that the row is of the program before M12, how it was served, and the newest
  proof's multiple. The proofs of M9 and M10 are kept in `out/m12/earlier-proofs` for step 6 of `scripts/m12-exit-test.sh`.
- Tests: `scripts/test-all.sh` (`--quick` covers the pass, batches natively and in the guest, the verifier's
  comparison and the Python oracle on the synthetic models, and `model/m12_proofs.py` on two made-up records and
  on the two records); `scripts/m12-exit-test.sh` alone, after both set-ups. Figures: `model/m12_stage2.py`, with
  `--proofs` those of part B.

## The cost of an inner-product precompile (milestone M13)

SP1's precompile path read in its source, the check's sums through SP1's existing 256-bit multiply-add measured in
SP1's executor as a variant, and a dedicated inner-product table projected by a script. Nothing rented, nothing
proved, no fork of SP1 built. The record is `research/runs/M13-exit-test.md`; the plan is `plan/BUILD-PLAN.md`,
"Milestone M13"; the README is `crates/README.md`, "The variant of milestone M13".

- **The variant is never a recorded program.** `crates/check/src/wide.rs`, compiled only with the feature
  `sums-uint256` (and `sums-uint256-selftest`), which the guests' features of the same names turn on and
  `crates/sp1/build.rs` passes only when `INTGPT2_GUEST_FEATURES` and `INTGEMMA3_GUEST_FEATURES` name them, both or
  neither. It repeats the code of `checked.rs` and `checks.rs` with the sums replaced, because changing that code
  would change the recorded programs. A change to the check must be made in both, and `cargo test -p intgpt2-check
  --features sums-uint256-selftest` holds them together; `scripts/m13-runs.sh` builds the recorded programs again
  at its end and requires their files.
- **What it showed is of SP1's executor**: cycles and prover gas, one run each, not proving times. SP1's 256-bit
  multiply-add costs more prover gas than the loop (1.110 and 1.087 times on the full requests). Never write that it
  makes a proof cheaper.
- **The projection is a projection**: `model/m13_precompile.py` keeps every row of memory of the recorded run, puts a
  row of the table per term between a lower bound it counts and a row of SP1's 256-bit table, and takes time to
  follow gas at the rate of M12's third machine. State that assumption wherever its figures stand, and that
  milestone M10 found gas did not predict time across programs. The ceiling in gas (1.62 and 1.51 times) is not the
  ceiling in cycles (1.96 and 1.90 times).
- **No table for now, by the owner's decision** (`plan/DECISIONS.md`, D-020, which settled P-11). The README states the
  projection's best case only, since D-021 as 63,800x and 80,500x (6.38 x 10^4 and 8.05 x 10^4 times serving), said
  to be the best case and projected, if proving time follows prover gas; the gas ratios (1.46 and 1.38 times) and
  the range stay in `RESULTS.md` and the record. A fork of
  SP1 changes its executor, its
  core machine, its map of recursion keys and its verifier's root; proofs made with it verify only with the fork's
  verifier, and every figure made with it must say so. Do not start it in a build session without a new decision of the owner.
- No security claim, for the variant or for a table that was not built.
- Tests: `scripts/test-all.sh` (`--quick` runs the variant's native tests and `tests/m13/test_m13_precompile.py`);
  `scripts/m13-runs.sh` alone for the runs, about an hour, after both set-ups.

## When a figure in `docs/` changes

Change the script, rerun it, update every document that quotes the figure (search for the old value), and
add a line to `research/log.md`.
