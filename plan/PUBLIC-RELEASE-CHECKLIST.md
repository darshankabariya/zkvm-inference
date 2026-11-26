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
- [ ] `python3 -I model/m1_products.py` and `python3 -I model/m1_runs.py` reproduce the blocks they are
      quoted with in sections 7 and 8 of `research/runs/M1-exit-test.md`.
- [ ] `python3 -I model/m2_guest.py` reproduces the block it is quoted with in section 6 of
      `research/runs/M2-exit-test.md`.
- [ ] The transcripts in `research/runs/` and the lockfiles under `spike/` and `crates/` contain no home
      paths, user names or host names.
- [ ] Every number has a grade and a source. Rough estimates are called rough estimates.
- [ ] The sources in `docs/06-sources.md` still resolve; the dates and commits are stated.
- [ ] Figures that have gone stale since 20 Nov 2026 (leaderboard rates, release versions) are either
      refreshed or marked with their date.

## Claims

- [ ] The README says in its first lines what exists: since milestone M5 a command that proves and a
      verifier, and of GPT-2 one proof of each of three requests, of 16 + 16 and 64 + 64 tokens (M5) and of
      the full request of 512 + 512 tokens (M6), and of the cheaper program of M7 one proof each of 16 + 16 and
      512 + 512 tokens (M8), and of that program at M9 six of 16 + 16 tokens, five on one machine and one on a
      machine of the kind of M8, and one of 512 + 512 tokens, with no security claim; and the multiple of serving cost of GPT-2 124M measured
      since on the same model of card, 8.02 x 10^4 for the full request since M9, with what it is not (one L40S
      over one L40S, serving untuned, float served and integer proved), if that is still true. Since milestone M2 there is a
      guest program, and since milestone M3 it checks its matrix products instead of computing them; the README
      must not present the check as sound or secure.
- [ ] The rental provider's clause on benchmarks was decided on before any proving time measured on a
      rented machine is published (`research/evidence/sp1-findings.md`, section H13); no rental price and no
      offer of the card of part B of M5 is tracked. Part B's proving time is tracked since 23 Nov 2026
      (`research/runs/M5-exit-test.md`, and the documents that quote it), and so is the proving time of M6
      (`research/runs/M6-exit-test.md`), so this comes before the repository goes public. The serving times
      of GPT-2 124M were measured on a rented machine too, from the same provider, and are tracked since
      24 Nov 2026 (`research/runs/serving-time.md`): the same decision covers them.
- [ ] The provider's clause on prices was decided on for the rental index that the money figures use,
      which ethproofs makes from that provider's RTX 5090 offers (section H13 says which files have it or
      figures computed from it): it stays, is replaced or is taken out.
- [ ] Nothing presents the ideas as new. `docs/03-prior-art.md` is linked from the README.
- [ ] No security level is claimed. Draft specifications say "Draft".

## Housekeeping

- [ ] Licence chosen and added (decision P-2).
- [ ] Repository name final (decision P-1); description and topics set.
- [ ] `CLAUDE.md` contains nothing the owner would not want public.
- [ ] The owner has approved the section of `CLAUDE.md` on milestone M5. A session replaced a false sentence in
      it, in the bullet on the scripts for the GPU machine, on 23 Nov 2026; no approval of that is recorded
      (`research/log.md`, the entries of that day). The edits of `CLAUDE.md` for milestone M6 (commit `43714f5`)
      were made by the session that directs the build on the owner's word in that session ("yes, you can edit
      CLAUDE.md for M6"), as the commit message and the log say.
- [x] `CLAUDE.md` no longer says that no proof of GPT-2 124M exists and that part B of M5 is to make one. Both
      were wrong since 22 Nov 2026 (UTC), and four more places of it were incomplete; what was changed is in
      `research/log.md`.
- [ ] A short note on how to report an error in the numbers (issues enabled, or a contact line).
- [ ] Model licences checked for anything redistributed. Nothing is redistributed today: no weights and no
      vocabulary files of GPT-2 are tracked, and `git ls-files` shows no file under `out/` or
      `attachments/raw/`. The integer weights file that `scripts/m1-setup.sh` writes is made from GPT-2's
      weights. GPT-2's licence says its notices "shall be included in all copies or substantial portions
      of the Software"; before that file is ever published, check what this asks of it.
- [ ] The prompts and the calibration text under `tests/prompts/` and `convert/calibration/` were written
      for this repository; no third-party text was added to them since.
- [ ] Token ids that GPT-2 wrote are tracked: `tests/expected/gpt2-int.greedy.txt` and
      `tests/requests/gpt2-16x16.txt` (greedy replies of 16 tokens to this repository's own prompts),
      `tests/requests/gpt2-512x512.txt` (512 tokens), and the transcripts, as the table of what is tracked in
      `BUILDING.md`, "Set up", says; the one of M5 has the replies of 16 and of 64 tokens in hexadecimal, the one of M6 the
      reply of 512 tokens.
      GPT-2's licence says its notices "need not be included with content created by the Software";
      confirm that reading before going public.

## The owner's requirements of 26 Nov 2026 (milestone M11)

- [ ] The README presents the idea and four stages with their results (Stage 1: the whole model as code; Stage 2: the
      check of the products and a fed GPU; Stage 3: an inner-product precompile; Stage 4: a tensor unit with the
      weights outside the VM), and no internal milestone number; the details are linked, not repeated.
- [ ] At most four animated SVG figures in the README: CSS only, no script, no external font, readable in light and
      dark, meaningful still and under reduced motion; every number in them stated in the README with its grade.
- [ ] Two architectures proved by one prover (milestone M10), with the table of what the second touched; no sentence
      says that any model works today.
- [ ] A roadmap by stage in the README, and `plan/ROADMAP.md` to match.
- [ ] `INTEGRATION.md` (operators), `BUILDING.md` (builders, up to date) and `ADDING-A-MODEL.md` (model authors).
- [ ] `LICENSE-MIT` and `LICENSE-APACHE` added, the manifests' `license` fields set (D-013).
- [ ] No tracked file names the rental provider; no dollar figure is computed from a provider's prices (D-014).
- [ ] The commits that name the provider, or hold anything ruled out above, are listed in the pull request; history
      is not rewritten without the owner's decision.
- [ ] What the Gemma Terms of Use ask of this repository (recorded at milestone M10) is met where it applies; the
      model is named factually, with no logo and no suggestion of endorsement; no weights of the model and no integer
      weights file are tracked.

## Found at milestone M10 (26 Nov 2026), for milestone M11

- [ ] `BUILDING.md` says that the checkout needs symbolic links: `crates/guest`, `crates/guest-gemma3` and
      `crates/verifier-gemma3` reach other crates and source files through links that git stores as links. On
      Windows git makes them only with `core.symlinks` set (and the right to create links); without them
      those three do not build. Not tried on Windows.
- [ ] Wherever Gemma 3 270M is named: that it is Google's model, released under the Gemma Terms of Use, with the
      link; that `scripts/m10-setup.sh` downloads it, from which repository, and that whoever runs it is bound by
      those terms and by the Gemma Prohibited Use Policy. What the terms ask, with short quotations:
      `research/evidence/gemma3-findings.md`, section G6.
- [ ] The files of Gemma 3 270M come from a copy without an access form (`scripts/m10-setup.sh`), held to the
      hashes that Hugging Face publishes for Google's repository. The owner's decision of 26 Nov 2026; the
      set-up section of `BUILDING.md` must say it as plainly as the script does.
- [ ] The claim "a new model is a new program, not a new prover" is quoted with what milestone M10 found: no
      line of the check, the claim, the verifier's code or SP1 changed, and `crates/check` gained two functions
      that take the sizes of the products from the model (`crates/README.md`, "A second architecture";
      `python3 -I model/m10_touched.py`).

