# Contributing, and reporting an error

This is an open research project with one maintainer, and contributions of every size are welcome: a question,
an idea, a wrong number, a review of the check, a new model, a pull request. To start a conversation, open an
issue; nothing needs to be finished first. Templates for a bug, a model and a roadmap item are offered, and a
blank issue is fine too. Working on a proof of inference
yourself, with another prover? Comparing notes is welcome too.

## Where help counts most

- **A review of build B's checks and its bound.** Build B states one conjectured bound (D-026), on a heuristic basis
  and with no written argument for its protocol as composed (`SECURITY.md`; the bound written out in
  `research/soundness-bound-build-b.md`). That argument is the largest missing piece; so is a case the guest accepts
  and must not, written as a failing test (below). The first design's check, `specs/SPEC-0002-checked-matmul.md`, is
  a draft that nobody else has reviewed, and its section 9 is a sketch.
- **Another model.** With build B a model is a description; `ADDING-A-MODEL.md` says what the two models added
  through the library took, and under which terms each was released; `docs/08-model-coverage.md` says which
  operations would cover more models.
- **A lower multiple.** Stage 4's first item is 1,000x for GPT-2 124M's full request (`plan/ROADMAP.md`, "Now");
  where the time goes is in `RESULTS.md` and the records. An idea, a measurement or a patch is welcome.
- **Other hardware.** Another NVIDIA card, several GPUs, or a GPU that is not NVIDIA's.
- **A number checked again.** The next section says how to report one that does not match.

## A number is wrong, or does not match its record

Open an issue with:

- the file and the number as it stands;
- what you got instead, and the command that gave it (`BUILDING.md`, "Reproduce the numbers", has the script
  behind each figure; `python3 -I model/public.py --check` holds the figures of `README.md` and
  `INTEGRATION.md` to the records);
- your machine and the versions of the tools, if the number is one you measured.

Every number here has a grade (measured, derived, projected or asserted, defined in `README.md`) and a source: a
record under `research/runs/` or a script under `model/`. An error can be in the record, in the script, or in
a document that quotes an old value; say which if you can tell. A correction changes the script first, then
every document that quotes the figure, and adds a line to `research/log.md`.

A pull request that corrects the number is as welcome.

## A flaw in the check, the guest or the verifier

No security claim is made for this code: the specification of the check is a draft that nobody else has
reviewed (`specs/SPEC-0002-checked-matmul.md`), and nothing here is audited or deployed. So most flaws can be an
ordinary issue; what you would rather not post goes through GitHub's private vulnerability reporting
([`SECURITY.md`](SECURITY.md)). A failing test is the best report. The tamper tests under `crates/host` and
`crates/sp1` show how a case that the guest must refuse is written, with the reason it must name.

## A change

- Changes reach `main` through a pull request from a dated branch; the pull request template lists the checks.
- `scripts/test-all.sh --quick` must pass. It needs no download.
- A change under `crates/model`, `crates/check`, `crates/claim` or a guest changes a guest program, even a
  moved line, and with it the program's key and every recorded figure of that program. The tests in
  `crates/sp1/tests/program.rs` and `crates/sp1/tests/gemma3.rs` fail on purpose when that happens. Say in the pull
  request that the change is meant.
- A new number comes with its grade and its source. A derived number comes out of a script under `model/`.
- No weights, tokenizer files, hints or proofs of a model are tracked, and no text or data of a third party.
- About other systems: cite, compare like with like, and say what was not verified.

## A model, or an item for the roadmap

A model: [`ADDING-A-MODEL.md`](ADDING-A-MODEL.md). An item for the roadmap: an issue from the template "Milestone
proposal", with its goal, exit test, stop rule and GPU-hours cap ([`plan/ROADMAP.md`](plan/ROADMAP.md), "How it is
kept"). The maintainer decides whether it enters.

## Licence of contributions

Unless you state otherwise, a contribution that you submit for inclusion is licensed as the repository is,
under either the Apache License, Version 2.0 or the MIT license, at the option of whoever uses it, without
further terms.
