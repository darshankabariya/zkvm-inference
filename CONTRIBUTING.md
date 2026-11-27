# Contributing, and reporting an error

This is research code with one maintainer. The most useful thing a reader can do is find a number that is
wrong.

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

If issues are not enabled on the repository yet, a pull request that corrects the number is as welcome.

## A flaw in the check, the guest or the verifier

No security claim is made for this code: the specification of the check is a draft that nobody else has
reviewed (`specs/SPEC-0002-checked-matmul.md`), and nothing here is audited or deployed. So there is nothing to
disclose privately: open an issue. A failing test is the best report. The tamper tests under `crates/host` and
`crates/sp1` show how a case that the guest must refuse is written, with the reason it must name.

## A change

- Changes reach `main` through a pull request from a dated branch.
- `scripts/test-all.sh --quick` must pass. It needs no download.
- A change under `crates/model`, `crates/check`, `crates/claim` or a guest changes a guest program, even a
  moved line, and with it the program's key and every recorded figure of that program. The tests in
  `crates/sp1/tests/program.rs` and `crates/sp1/tests/gemma3.rs` fail on purpose when that happens. Say in the pull
  request that the change is meant.
- A new number comes with its grade and its source. A derived number comes out of a script under `model/`.
- No weights, tokenizer files, hints or proofs of a model are tracked, and no text or data of a third party.
- About other systems: cite, compare like with like, and say what was not verified.

## A model, or an item for the roadmap

A model: [`ADDING-A-MODEL.md`](ADDING-A-MODEL.md). An item for the roadmap: an issue labelled `roadmap`, with
what it is, why, and what result would move it up or down ([`plan/ROADMAP.md`](plan/ROADMAP.md), "How this
roadmap is kept"). The maintainer decides whether it enters.

## Licence of contributions

Unless you state otherwise, a contribution that you submit for inclusion is licensed as the repository is,
under either the Apache License, Version 2.0 or the MIT license, at the option of whoever uses it, without
further terms.
