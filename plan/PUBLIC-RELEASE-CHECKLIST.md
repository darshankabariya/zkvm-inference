# Checklist before the repository goes public

Tick every box in one pull request. The switch from private to public is the owner's action.

## Content

- [ ] Every tracked file was read once more for private material: names of people who did not publish
      under them, correspondence, applications, internal notes of other projects, credentials, local paths.
- [ ] `git log -p` was skimmed for the same. History is published too.
- [ ] No third-party page, paper, data dump or source file is tracked. `attachments/raw/` is ignored and
      `git ls-files attachments` shows only `attachments/README.md`.
- [ ] Every quotation is short, marked as a quotation, and attributed.
- [ ] Every statement about another project is factual, sourced, and says what was not verified.
      Estimates for workloads a system was not built for are labelled as such.

## Numbers

- [ ] `python3 -I model/model.py` and `python3 -I model/designs.py` run, and every figure in `README.md` and
      `docs/` matches their output.
- [ ] `scripts/test-all.sh` passes, and `python3 -I model/m0_sp1.py` reproduces the derived block at the end
      of section 4 of `research/runs/M0-exit-test.md` down to the heading `== wall time and peak memory`,
      and section 8 of that file from that heading on.
- [ ] The transcripts in `research/runs/` and the lockfiles under `spike/` contain no home paths, user
      names or host names.
- [ ] Every number has a grade and a source. Rough estimates are called rough estimates.
- [ ] The sources in `docs/06-sources.md` still resolve; the dates and commits are stated.
- [ ] Figures that have gone stale since 20 Nov 2026 (leaderboard rates, release versions) are either
      refreshed or marked with their date.

## Claims

- [ ] The README says in its first lines that this is research with no prover code, if that is still true.
- [ ] Nothing presents the ideas as new. `docs/03-prior-art.md` is linked from the README.
- [ ] No security level is claimed. Draft specifications say "Draft".

## Housekeeping

- [ ] Licence chosen and added (decision P-2).
- [ ] Repository name final (decision P-1); description and topics set.
- [ ] `CLAUDE.md` contains nothing the owner would not want public.
- [ ] A short note on how to report an error in the numbers (issues enabled, or a contact line).
- [ ] Model licences checked for anything redistributed. Nothing is redistributed today.
