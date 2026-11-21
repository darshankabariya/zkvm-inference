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

- `docs/` is research only: the research map (`docs/README.md`), question, baseline, designs, prior art,
  choice of zkVM, open questions, sources, FAQ. No build planning goes here.
- `specs/` specifications. A spec that has not been reviewed says "Draft" at the top and makes no security
  claim.
- `plan/` is planning only: roadmap, decision log, architecture and build plan of the first prover, the
  checklist before going public, and the prompts that start the two kinds of session.
- Two kinds of session, kept apart. A research session explains and steers the research and starts from
  `plan/MASTER-SESSION-PROMPT.md`. A build session implements one milestone and starts from
  `plan/BUILD-SESSION-PROMPT.md`. If a session of one kind is asked for the other kind of work, say so.
- `model/` the cost model. `model.py` is the baseline; `designs.py` holds the design estimates; `m0_sp1.py`
  derives figures from the recorded M0 run.
- `research/log.md` what was done and found, newest last. `research/evidence/` quotes from primary sources.
  `research/runs/` one transcript per milestone exit test: date, machine, versions, commands, output.
- `scripts/` `test-all.sh` runs every test in the repository; each milestone adds its tests to it.
  `m0-exit-test.sh` is the exit test of milestone M0. `env.sh` finds the SP1 tools and scrubs machine paths
  from output.
- `spike/m0/` the toolchain spike of milestone M0: SP1 guest and host programs, its own Cargo workspaces.
  Throwaway; later milestones must not depend on it. See the section below.
- There is no prover code yet. When it arrives, give it its own top-level directory and its own section
  here.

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

## When a figure in `docs/` changes

Change the script, rerun it, update every document that quotes the figure (search for the old value), and
add a line to `research/log.md`.
