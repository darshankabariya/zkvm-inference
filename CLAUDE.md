# zkvm-inference: rules for AI coding sessions

Read `README.md` first, then `plan/ROADMAP.md` (current phase and backlog) and `plan/DECISIONS.md`.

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

- `docs/` numbered documents: question, baseline, designs, prior art, directions, open questions, sources.
- `specs/` specifications. A spec that has not been reviewed says "Draft" at the top and makes no security
  claim.
- `plan/` roadmap with a now / next / later backlog, the decision log, the checklist before going public.
- `model/` the cost model. `model.py` is the baseline; `designs.py` holds the design estimates.
- `research/log.md` what was done and found, newest last. `research/evidence/` quotes from primary sources.
- There is no prover code yet. When code arrives, give it its own top-level directory and its own section
  here.

## When a figure in `docs/` changes

Change the script, rerun it, update every document that quotes the figure (search for the old value), and
add a line to `research/log.md`.
