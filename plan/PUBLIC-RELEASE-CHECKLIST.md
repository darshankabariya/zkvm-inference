# Checklist before the repository goes public

Tick every box in one pull request. The switch from private to public is the owner's action.

**Gone through on 27 Nov 2026, at milestone M11**, by a session that had not built the repository. Under each
box: how it was checked, and what was found. The commands and their output are in
`../research/runs/M11-exit-test.md`. A box is ticked when its check was made and came out; a box that only the
owner can tick is left open and says so. Four are left open: the description and topics, two on `CLAUDE.md`,
and what only the owner does after the merge, the decision on the history among it.

## Content

- [x] Every tracked file was read once more for private material: names of people who did not publish
      under them, correspondence, applications, internal notes of other projects, credentials, local paths.
  - *Checked:* the documents, scripts and source files were read, the transcripts and lockfiles searched:
    for home paths, host names, mail addresses, internet addresses, key and token formats, the owner's name,
    and the names of the owner's other projects (record, section 8). No home path, no host name, no mail
    address, no key, no token, no correspondence. The owner's GitHub user name stands in the URLs of this
    repository (`README.md`, `release/`, `scripts/verify-release.sh`, `plan/BUILD-SESSION-PROMPT.md`), where
    it must. The paths `/root/...` in two serving scripts and their records are those of a rented container.
  - *Found and changed:* a remark on the rental account beside the rental (three places), taken out; the
    name of the rental tool in two session prompts, taken out.
  - *For the owner's judgement, left as written:* `BUILD-PLAN.md` (the plan of M8) and
    `BUILD-SESSION-PROMPT.md` keep the owner's planning words on the rental: that an account had credit left
    and would not be topped up, that later work was to move to another provider, and the default path of an
    SSH public key. No amount, no name, no key.
- [x] `git log -p` was skimmed for the same. History is published too.
  - *Checked:* every commit's tree and diff searched for the same patterns (record, section 6). No home path
    in any commit. *Found, and not changed, because history is not rewritten without the owner's decision:*
    the rental provider's name in the tree of 176 commits, the rental index and the dollar figures computed
    from it in the same 176, the remark on the rental account in 60 and in one commit message; the owner's own
    address as author of every commit that was not a merge made on GitHub; a link to the coding session in
    most commit messages. Three more commits with the provider's name are on two branches that were never
    merged; GitHub holds 23 branches and the head of every pull request. The lists and the counts are in the
    record and in the pull request.
- [x] No third-party page, paper, data dump or source file is tracked. `attachments/raw/` is ignored and
      `git ls-files attachments` shows only `attachments/README.md`.
  - *Checked:* `git ls-files attachments out` prints `attachments/README.md` alone. The one third-party text
    that is tracked whole is the Apache License in `LICENSE-APACHE`, which is there to be the licence.
- [x] Every quotation is short, marked as a quotation, and attributed.
  - *Checked:* the quoted passages of 40 characters or more in the 46 documents outside `research/runs/` were
    listed by length (693 of them), and the longest read: the longest verbatim quotation is about 600
    characters, a comment of a source file, with its file and lines. A sample, not every passage. The reading
    of the rental provider's terms, which held several quotations, is now a summary (D-014).
- [x] Every statement about another project is factual, sourced, and says what was not verified.
      Estimates for workloads a system was not built for are labelled as such.
  - *Checked:* the statements that M11 wrote (`README.md`, "Related work"; `docs/03-prior-art.md`, DeepProve)
    are each from the project's own README at a named commit, marked asserted and not reproduced, with the
    difference in request shape and hardware said. The statements of the older documents (`docs/01-baseline.md`,
    section 3, `docs/03-prior-art.md`, `docs/04-zkvm-choice.md`) were read again by a verifier of M11 in its
    second round, about 145 of them: nothing disparaging, the body sourced and graded, and five places with a
    source or a grade missing, which were then given one or made to say what was not read (record, section
    10). The sources themselves were not opened again for this.

## Numbers

- [x] `python3 -I model/model.py` and `python3 -I model/designs.py` run, and every figure in `README.md` and
      `docs/` matches their output.
  - *Checked:* both run in the first step of `scripts/test-all.sh`. `README.md` no longer quotes a figure of
    either: its figures are those of `python3 -I model/public.py --check`, which passes. For `docs/`: the two
    scripts print what they printed on `main` except the lines that lost a dollar figure (D-014), and the
    documents that quoted those lines were changed with them; one of the two verifiers compared 20 figures of
    `docs/01-baseline.md` and 14 of `docs/02-designs.md` with the output: all match. A comparison of every
    figure of `docs/` was not made.
- [x] `scripts/test-all.sh` passes, and `python3 -I model/m0_sp1.py` reproduces the derived block at the end
      of section 4 of `research/runs/M0-exit-test.md` down to the heading `== wall time and peak memory`,
      and section 8 of that file from that heading on.
  - *Checked:* the whole suite in a fresh clone, every exit test with it: `ALL TESTS PASSED` in 4,388.88 s, in
    its second run; the first went across a sleep of the laptop, which failed one test that measures time by
    the clock (record, section 5). Of the 148 lines that `m0_sp1.py` prints,
    141 stand in the record word for word and 7 with the same numbers in other words: the script says "assumed
    at this milestone" since milestone M3 where the record says "assumes" (record, section 7).
- [x] `python3 -I model/m1_products.py` and `python3 -I model/m1_runs.py` reproduce the blocks they are
      quoted with in sections 7 and 8 of `research/runs/M1-exit-test.md`.
  - *Checked:* all 43 and all 19 lines stand in the record word for word.
- [x] `python3 -I model/m2_guest.py` reproduces the block it is quoted with in section 6 of
      `research/runs/M2-exit-test.md`.
  - *Checked:* 99 of 101 lines word for word. The two others are lines that the record itself lists as
    reworded since ("Three lines ... are worded differently now"), with the same figures; the third of those
    three is the line that lost its dollar figure at M11 and stands in the record as the script prints it now.
- [x] The transcripts in `research/runs/` and the lockfiles under `spike/` and `crates/` contain no home
      paths, user names or host names.
  - *Checked:* searched (record, section 8): none. Lockfiles hold no `path = "/` and no `file://`.
- [x] Every number has a grade and a source. Rough estimates are called rough estimates.
  - *Checked:* for the documents that M11 wrote: a verifier traced about 45 numbers of `README.md`, 24 of
    `INTEGRATION.md` and 54 of `ADDING-A-MODEL.md` to a script or a record, each with its grade, and found none
    wrong; `model/public.py --check` holds the README's to the records. The stages with no script behind an
    estimate say "not estimated yet". The older documents were not gone through number by number again.
- [x] The sources in `docs/06-sources.md` still resolve; the dates and commits are stated.
  - *Checked:* every link of the file was asked for once on 27 Nov 2026 (record, section 8, with the answers
    that were not a success). Two entries are a base address followed by page names; the pages were asked for.
- [x] Figures that have gone stale since 20 Nov 2026 (leaderboard rates, release versions) are either
      refreshed or marked with their date.
  - *Checked:* SP1's newest release on 27 Nov 2026 is `v6.10.0`, the one pinned here. The leaderboard rates in
    `docs/01-baseline.md` and the evidence files carry their dates (20 Nov 2026 and the week they are of) and
    were not refreshed. ethproofs' price index and costs are gone (D-014).

## Claims

- [x] The README says in its first lines what exists: since milestone M5 a command that proves and a
      verifier, and of GPT-2 one proof of each of three requests, of 16 + 16 and 64 + 64 tokens (M5) and of
      the full request of 512 + 512 tokens (M6), and of the cheaper program of M7 one proof each of 16 + 16 and
      512 + 512 tokens (M8), and of that program at M9 six of 16 + 16 tokens, five on one machine and one on a
      machine of the kind of M8, and one of 512 + 512 tokens, with no security claim; and the multiple of serving cost of GPT-2 124M measured
      since on the same model of card, 8.02 x 10^4 for the full request since M9, with what it is not (one L40S
      over one L40S, serving untuned, float served and integer proved), if that is still true. Since milestone M2 there is a
      guest program, and since milestone M3 it checks its matrix products instead of computing them; the README
      must not present the check as sound or secure.
  - *Checked:* since M11 the README's first lines say it by stage and not by milestone: two models proved end
    to end, no security claim; the table under the figure has each full request with its proving time, where
    it was verified and its multiple, and the lines under it say what the multiple is not. The count of proofs
    of each request is in `RESULTS.md`. Nowhere does the README call the check sound or secure: it says "No
    security claim" beside the check, beside the plan of spot checks, and in what is not done yet (since
    D-022, 29 Nov 2026, the section "Why you might not want this yet" is gone).
- [x] The rental provider's clause on benchmarks was decided on before any proving time measured on a
      rented machine is published (`research/evidence/sp1-findings.md`, section H13); no rental price and no
      offer of the card of part B of M5 is tracked. Part B's proving time is tracked since 23 Nov 2026
      (`research/runs/M5-exit-test.md`, and the documents that quote it), and so is the proving time of M6
      (`research/runs/M6-exit-test.md`), so this comes before the repository goes public. The serving times
      of GPT-2 124M were measured on a rented machine too, from the same provider, and are tracked since
      24 Nov 2026 (`research/runs/serving-time.md`): the same decision covers them.
  - *Checked:* decided by the owner on 26 Nov 2026 (`DECISIONS.md`, D-014): the times stay, as measurements of
    this repository's programs on "one rented NVIDIA L40S", with no provider named. No price and no offer is
    in a tracked file (searched).
- [x] The provider's clause on prices was decided on for the rental index that the money figures use,
      which ethproofs makes from the RTX 5090 offers of a rental marketplace (section H13 says which files have it or
      figures computed from it): it stays, is replaced or is taken out.
  - *Checked:* decided by D-014: taken out, with every figure computed from it; GPU-hours stand in their
    place. Done at M11 in the files that H13 lists, and searched for afterwards: no line of a tracked file
    holds the index's value or a dollar figure of the estimates.
- [x] Nothing presents the ideas as new. `docs/03-prior-art.md` is linked from the README.
  - *Checked:* the README says "None of these ideas is new" with the link, and names Freivalds' check with its
    year. It says what the repository adds: a built and measured version on a general-purpose zkVM.
- [x] No security level is claimed. Draft specifications say "Draft".
  - *Checked:* the four files under `specs/` each begin with "Status: **Draft**". No document gives a
    security level; the new ones say "No security claim" where a proof, the check or a refusal is spoken of.

## Housekeeping

- [x] Licence chosen and added (decision P-2).
  - *Checked:* D-013. `LICENSE-MIT`, `LICENSE-APACHE` (the text as the Apache Software Foundation publishes
    it), `license = "MIT OR Apache-2.0"` in every Cargo manifest and in `convert/pyproject.toml`, a section in
    the README. *For the owner:* the copyright line of `LICENSE-MIT` says "The zkvm-inference authors".
- [ ] Repository name final (decision P-1); description and topics set.
  - The name is final (D-012). **Left open: the description and the topics are the owner's to set.** On
    27 Nov 2026 the description read "Research: proving llm inference in a general-purpose zkVM" and there
    were no topics. The pull request of M11 proposes both.
- [ ] `CLAUDE.md` contains nothing the owner would not want public.
  - **Left open: the owner's judgement.** What a reader finds in it: the rules of this repository, the layout,
    one section per milestone; that machines were rented and that the owner gives the go-ahead for a cost; no
    name, path, key, price or provider.
- [ ] The owner has approved the section of `CLAUDE.md` on milestone M5. A session replaced a false sentence in
      it, in the bullet on the scripts for the GPU machine, on 23 Nov 2026; no approval of that is recorded
      (`research/log.md`, the entries of that day). The edits of `CLAUDE.md` for milestone M6 (commit `43714f5`)
      were made by the session that directs the build on the owner's word in that session ("yes, you can edit
      CLAUDE.md for M6"), as the commit message and the log say.
  - **Left open: the owner's.** M11 changed that bullet again, because D-014 made its sentence on the
    provider's name false, and added a section on M11 and the new files to the layout: one commit of its own,
    for the owner to approve or revert.
- [x] `CLAUDE.md` no longer says that no proof of GPT-2 124M exists and that part B of M5 is to make one. Both
      were wrong since 22 Nov 2026 (UTC), and four more places of it were incomplete; what was changed is in
      `research/log.md`.
- [x] A short note on how to report an error in the numbers (issues enabled, or a contact line).
  - *Checked:* `CONTRIBUTING.md`, linked from the README's section on grades. Issues were enabled on the
    repository on 27 Nov 2026 (read from its settings, not changed).
- [x] Model licences checked for anything redistributed. Nothing is redistributed today: no weights and no
      vocabulary files of GPT-2 are tracked, and `git ls-files` shows no file under `out/` or
      `attachments/raw/`. The integer weights file that `scripts/m1-setup.sh` writes is made from GPT-2's
      weights. GPT-2's licence says its notices "shall be included in all copies or substantial portions
      of the Software"; before that file is ever published, check what this asks of it.
  - *Checked:* nothing under `out/` or `attachments/raw/` is tracked. The same holds for Gemma 3 270M. What
    D-016 publishes is two proof files, as assets of a release: each holds a model commitment, token ids and
    a proof, and no weight. The integer weights files are published nowhere.
- [x] The prompts and the calibration text under `tests/prompts/` and `convert/calibration/` were written
      for this repository; no third-party text was added to them since.
  - *Checked:* `git log` of the two folders: the texts (`prompts.json`, `calibration.json`) were added in one
    commit at milestone M1 and never changed; milestone M10 added three files of token ids of the same texts.
- [x] Token ids that GPT-2 wrote are tracked: `tests/expected/gpt2-int.greedy.txt` and
      `tests/requests/gpt2-16x16.txt` (greedy replies of 16 tokens to this repository's own prompts),
      `tests/requests/gpt2-512x512.txt` (512 tokens), and the transcripts, as the table of what is tracked in
      `BUILDING.md`, "Set up", says; the one of M5 has the replies of 16 and of 64 tokens in hexadecimal, the one of M6 the
      reply of 512 tokens.
      GPT-2's licence says its notices "need not be included with content created by the Software";
      confirm that reading before going public.
  - *Checked:* the licence at the pinned commit was fetched again on 27 Nov 2026 and has both sentences as
    quoted. Replies of the model are content created with it. This is a reading of the text, not legal
    advice. The proof of GPT-2 124M in the release holds such a reply too.

## The owner's requirements of 26 Nov 2026 (milestone M11)

- [x] The README presents the idea and four stages with their results (Stage 1: the whole model as code; Stage 2: the
      check of the products and a fed GPU; Stage 3: an inner-product precompile; Stage 4: a tensor unit with the
      weights outside the VM), and no internal milestone number; the details are linked, not repeated.
  - *Checked:* by reading, and by a search of the README for `M0` to `M11` outside the addresses of its
    links: none (the records' file names carry them). Stages 3 and 4 say "not estimated yet". 269 lines.
- [x] At most four animated SVG figures in the README: CSS only, no script, no external font, readable in light and
      dark, meaningful still and under reduced motion; every number in them stated in the README with its grade.
  - *Checked:* four, written by `model/figures.py`, whose `--check` holds the tracked files to what it writes
    and refuses a script, a link, an external font or image and an animation that is not CSS. Each was looked
    at as a picture in both colour schemes, still and in the middle of its animation (record, section 9).
    **How they render on GitHub in both themes is for the owner to look at.**
- [x] Two architectures proved by one prover (milestone M10), with the table of what the second touched; no sentence
      says that any model works today.
  - *Checked:* README, "Works with": the table from `python3 -I model/m10_touched.py`, and the sentence "It
    does not work for any model today; two are built." Since D-022 (29 Nov 2026) the table is in
    `ADDING-A-MODEL.md` only, and the README says "Two are proved so far" beside what the second touched.
- [x] A roadmap by stage in the README, and `plan/ROADMAP.md` to match.
  - *Checked:* `ROADMAP.md` rewritten by stage, with the rules that keep it; every item of the backlog it
    replaced is in a stage. The README's table is its summary, with the date of the review.
- [x] `INTEGRATION.md` (operators), `BUILDING.md` (builders, up to date) and `ADDING-A-MODEL.md` (model authors).
- [x] `LICENSE-MIT` and `LICENSE-APACHE` added, the manifests' `license` fields set (D-013).
  - *Checked:* and both guest programs are still the recorded files after it (`crates/sp1/tests/program.rs`,
    `crates/sp1/tests/gemma3.rs`).
- [x] No tracked file names the rental provider; no dollar figure is computed from a provider's prices (D-014).
  - *Checked:* searched after the change: no line of a tracked file holds the name. The reading of the terms
    with its quotations is kept outside git. The verifiers' rounds reworded further sentences for the same
    decision (record, section 10).
- [x] The commits that name the provider, or hold anything ruled out above, are listed in the pull request; history
      is not rewritten without the owner's decision.
- [x] What the Gemma Terms of Use ask of this repository (recorded at milestone M10) is met where it applies; the
      model is named factually, with no logo and no suggestion of endorsement; no weights of the model and no integer
      weights file are tracked.
  - *Checked:* nothing of the model is tracked. The README and the guides say whose model it is, under which
    terms, and that naming it suggests no endorsement. The release's notes carry the notice that section 3.1
    words, beside the Gemma proof, with `release/v0.1.0/NOTICE-gemma.txt` as a third asset, and say that the
    other three conditions of that section are not carried: whether a proof is a Model Derivative is not
    established, and whether more is owed is the owner's to decide before the release.

## Found at milestone M10 (26 Nov 2026), for milestone M11

- [x] `BUILDING.md` says that the checkout needs symbolic links: `crates/guest`, `crates/guest-gemma3` and
      `crates/verifier-gemma3` reach other crates and source files through links that git stores as links. On
      Windows git makes them only with `core.symlinks` set (and the right to create links); without them
      those three do not build. Not tried on Windows.
  - *Checked:* `BUILDING.md`, "Symbolic links, and Windows".
- [x] Wherever Gemma 3 270M is named: that it is Google's model, released under the Gemma Terms of Use, with the
      link; that `scripts/m10-setup.sh` downloads it, from which repository, and that whoever runs it is bound by
      those terms and by the Gemma Prohibited Use Policy. What the terms ask, with short quotations:
      `research/evidence/gemma3-findings.md`, section G6.
  - *Checked:* every document and script that names the model was listed with whether it names the terms
    (record, section 8). The sentence is now in each document a reader starts from and in each script that
    handles the model's files. Source files that only carry `gemma3` as the name of an architecture, the
    plans and the records were left.
- [x] The files of Gemma 3 270M come from a copy without an access form (`scripts/m10-setup.sh`), held to the
      hashes that Hugging Face publishes for Google's repository. The owner's decision of 26 Nov 2026; the
      set-up section of `BUILDING.md` must say it as plainly as the script does.
  - *Checked:* `BUILDING.md` says it in bold: every record was made from the copy. Since M11 the script asks
    Google's repository first and falls back to the copy; of the first source only the refusal, a wrong file
    and the fallback could be tried, because the project's access was still pending (record, section 3). A
    verifier found that the first version of this never reached the hub: the scripts' common settings keep
    the Hugging Face tools offline, so its "refusal" was not Google's. Corrected; the refusal recorded now is
    the hub's own answer.
- [x] The claim "a new model is a new program, not a new prover" is quoted with what milestone M10 found: no
      line of the check, the claim, the verifier's code or SP1 changed, and `crates/check` gained two functions
      that take the sizes of the products from the model (`crates/README.md`, "A second architecture";
      `python3 -I model/m10_touched.py`).
  - *Checked:* the README quotes it once, above the table of what changed, and ends: "not in its strict form
    for the check". `ADDING-A-MODEL.md` says the same.

## Found at milestone M11 (27 Nov 2026)

- [x] The two set-up scripts can run in either order. Run after `scripts/m10-setup.sh`, `scripts/m1-setup.sh`
      removed the package that reads Gemma's tokenizer, and a test of the second architecture failed in the
      whole suite. Found in a fresh clone; `scripts/m1-setup.sh` now leaves that package in place.
- [x] The one command of `scripts/m10-setup.sh` that asks Google's repository runs without the offline
      setting that every script inherits (found by a verifier, above).
- [ ] **For the owner, after the merge:** create the release `v0.1.0` with the two proofs and the notice
      (`../release/README.md` has the commands); switch the repository to public; set the description and the
      topics; decide what to do about the history. Until the release exists, `git checkout v0.1.0` and the
      download in `scripts/verify-release.sh` do not work. The owner said at the end of the session of M11 that
      both wait until the open items of stage 2 are done; three of those change both guest programs, after
      which the release needs new proofs and this checklist another pass.

## Re-checked at milestone M12, part A (28 Nov 2026)

Milestone M12 comes before the repository goes public (`DECISIONS.md`, D-017), so everything it adds is held to
this checklist. This pass covers part A, by the session that built it; part B, the proofs on a rented machine,
was not started, and what it adds needs a pass of its own. The files gone through are those that
`git diff --name-only 69d6616` lists, read by a script that was first shown to match a made-up line.

- [x] **Nothing private in what M12 added.** No home path, no name of a person, no e-mail address, no internet
      address, no key or token in any file M12 added or changed. The transcripts of the record are scrubbed of
      this machine's paths by the scripts that wrote them, and the record was searched once more after it was
      put together.
- [x] **No rental provider named, no price.** No tracked file names the provider, and no line that M12 added
      holds a dollar figure; the cost statement of part B is in machine-hours. Found and corrected: the prompt of
      M12 in `BUILD-SESSION-PROMPT.md`, written by the planning session, named the provider's command line by
      its path; the path is out, and a note there says so. The scripts of part B name no provider, host,
      account, key or price, and contact none.
- [x] **No third-party file copied.** The benchmark's page and three of its RFCs were fetched into
      `attachments/raw/m12-benchmark/`, which git ignores; `research/evidence/benchmark-batching.md` quotes
      seven sentences of them, each short, in quotation marks, with its place and the commit read. The patch to
      SP1's GPU server holds, as every patch does, the lines of SP1's source around what it changes: 30 lines of
      context and one removed line of two files, beside the 55 it adds, named as SP1's, with SP1's licence (MIT or Apache-2.0), its
      repository and its commit at the top of the file. Whether that is the right way to carry a patch to a
      public repository is for the owner; the alternative is a script that edits the files.
- [x] **Every number has a grade and a source.** The figures of part A are cycles and prover gas of single runs
      in SP1's executor (measured) and what `model/m12_stage2.py` computes from them (derived); the proving
      times in that script's last two tables are projected and say so; the batch figures that `INTEGRATION.md`
      states are held to the record by `model/public.py --check`.
- [x] **No security claim.** SPEC-0001, section 9, and SPEC-0002, section 10, say what a batch states and what it
      does not, that the sketch of section 9 does not cover challenges shared by several requests, and that the
      tamper cases of a batch show only that the changes they try are refused. The patch's header says that it
      is not SP1's code, that Succinct Labs has not reviewed it, and that no claim is made for it.
- [x] **About another project.** What the record and the roadmap say of the inference-proofs benchmark is what
      its documents say, quoted, with what was not read and with the sentence that can be read two ways; nothing
      is said about how its authors would rule. What is said of SP1's GPU server cites its source by file and
      line (H15), and the patch is called this repository's, not SP1's.
- [x] **Gemma 3 270M.** Each reader-facing file that M12 added and that names the model says that it is
      Google's, released under the Gemma Terms of Use, with the link (`scripts/m12-*.sh`, `model/m12_stage2.py`,
      the record). No weight of it is tracked: the new tracked files of the second model are token ids of this
      repository's own texts and the integer model's greedy replies to them (`tests/requests/gemma3-16x16-p0*.txt`,
      `tests/requests/gemma3-512x512-b.txt`, `tests/prompts/gemma3.long.second.tokens.txt`).
- [x] **The README's "Check a real proof yourself"** offered the proofs of M9 and M10, which the verifiers of
      this branch refuse for their program. Closed by part B and the proofs made after it: it names the newest proof of
      each model, made with SP1 as released, their SHA-256 and the times of `scripts/verify-release.sh` in a
      fresh clone (`research/runs/M12-full-requests.md`, section 15).
- [x] **Part B's additions**: see the next section.

## Re-checked at milestone M12, part B (28 Nov 2026)

Part B rented one machine, proved both models there and changed the documents with what it found. This pass
covers what `git diff --name-only 6a1b4f7` lists, the commit the machine ran, by the session that did it. Two
verifier agents that did not build M12 read it afterwards, each in a fresh clone; what they found is in the
record of M12, "The verifiers", and the boxes below are as they stand after their first round: before it the
note on the patched server was missing in eleven places and `release/README.md` named Gemma 3 270M without
its terms.

- [x] **Nothing of the rental in a tracked file.** No provider, account, host, address, price or credit: the
      files part B changed were searched for provider names, internet addresses, dollar figures, home paths,
      e-mail addresses and tokens, with a search first shown to find the budget caps that the plan has always
      held (the owner's limits, not figures computed from a provider's prices). The machine's log in the record
      names the card, the CPU model, the kernel and the container's limits, as the records of M8 to M10 do, and
      no host. The time the rental took is given in hours; what it cost is in the session's report only.
- [x] **Nothing private.** The transcripts of part B were written by the machine's script and by
      `scripts/m12-verify.sh`, which scrub paths; the folders of the machine's bundle are replaced by `BUNDLE` and
      `BASELINE`. No token of any kind was on the machine: the files for serving Gemma 3 270M were copied from
      the laptop, and GPT-2 124M's are public.
- [x] **Every number has a grade and a source.** The figures of part B are measured (the lines of the machine's
      log, the laptop's verification, the serving runs) or derived by `python3 -I model/m12_stage2.py --proofs`,
      whose every line stands in the record (`tests/m5/test_m12_proofs.py`); the two projections say that they
      are projections from one pair of runs. `model/public.py --check` holds the README's and
      `INTEGRATION.md`'s figures to the records.
- [x] **The patched GPU server is named beside every figure made with it**: the README until D-021 and D-022
      (29 Nov 2026), which took every such figure out of it, `INTEGRATION.md`, `RESULTS.md`,
      `ADDING-A-MODEL.md`, `BUILDING.md`, `crates/README.md`, the release's notes and the record, each with the
      sentence that the zkVM, its proof system and its verifier are SP1's own, and that the patch is not SP1's
      code and was not reviewed by Succinct Labs. Nothing says that the patch helps: it showed no gain.
- [x] **No claim that M12 made GPT-2 124M's headline better.** The README leads with the lowest multiple of
      each model (D-018): GPT-2 124M's is M9's, of the program before M12, served on another machine than its
      proof. By the owner's instruction the first table carries no note on that, and since D-021 (29 Nov 2026)
      the README lists no table of every proof: one sentence under its table of the stages says that GPT-2
      124M's best is of the program before M12, served on another machine, and that its newest proof shows no
      gain. `RESULTS.md` and `INTEGRATION.md` have the full account, with the newest proof's multiple. Gemma 3 270M's is of
      the program of M12, lower than M10's, on another machine than M10's. A multiple is of one request proved alone; the batches
      are stated per request of a batch.
- [x] **The release's two files were made with SP1 as released** (`research/runs/M12-full-requests.md`). The
      proofs made with the patched GPU server are named as such wherever their figures stand, and are not the
      release's.
- [x] **No security claim.** `VERIFIED` and `REFUSED` are explained where the release's proofs are offered; the
      refusals of the batch proofs are called changes that were tried.
- [x] **Gemma 3 270M.** The release's notes keep the notice and say what it does and does not do; each
      reader-facing file that part B changed and that names the model says once that it is Google's, released
      under the Gemma Terms of Use, with the link, or already did.
- [x] **The release is prepared, not created.** `release/v0.1.0/SHA256SUMS` and `NOTES.md` are tracked; the two
      proof files are in the ignored `out/release-v0.1.0/`. Creating the release, the tag and the switch to
      public are the owner's (`release/README.md`).
- [ ] **For the owner: git history holds the rental tool's name.** The prompt of M12 named it by the path of
      its command. The tree does not any more; the commits `0fbeea5`, `c313d83`, `d6db6e1` and `69d6616` (on
      `main`) and `bd2bc58`, `7f58990` and `ef7ba9b` (this branch) do. As at M11, history is not rewritten
      without the owner's decision (D-014).
- [x] **The proofs of the release were made with the patched GPU server** (the record of M12, "Open, for the
      owner", 2). Closed on 28 Nov 2026: both were proved again with SP1's released server, and the release's
      files are those proofs (`research/runs/M12-full-requests.md`).
- [x] **The record of the two later machines** (`research/runs/M12-full-requests.md`, added after this pass)
      was searched, with its two machines' logs, for a provider's or a tool's name, a host, an address, an
      account, a price, a token and an e-mail address: none. It names the card, the CPUs, the kernel, the
      driver and the container's quota, as the earlier records do. A verifier agent that did not write it made
      the same search (that record, "The verifiers").
