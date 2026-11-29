**What changes, and why:**

**Checks** (strike what does not apply):

- [ ] `scripts/test-all.sh --quick` passes.
- [ ] Every new number has a grade (measured, derived, projected or asserted) and a source: a record under
      `research/runs/` or a script under `model/`. A derived number comes out of a script, not prose.
- [ ] A changed figure is changed in every document that quotes it; `python3 -I model/public.py --check` and
      `python3 -I model/figures.py --check` pass; `research/log.md` has a line.
- [ ] Guest programs: this changes nothing under `crates/guest`, `crates/guest-gemma3`, `crates/model`,
      `crates/gemma3`, `crates/claim` or `crates/check`; or it does, on purpose, and the runs are recorded again
      (`crates/sp1/tests/program.rs` and `crates/sp1/tests/gemma3.rs` fail when a program changes).
- [ ] No security claim is added: nothing says the check or a proof is sound or secure.
- [ ] No private data: no personal data, credentials, correspondence, host, account, rental provider or price.
      Costs are GPU-hours.
- [ ] No third-party content copied: sources are cited with a link and a date or commit; short quotations are marked
      and attributed. No weights, tokenizer files, hints or proofs are tracked.
- [ ] About other systems: cited, like compared with like, what was not verified said; an estimate for a workload a
      system was not built for is not called a benchmark of it.
- [ ] If the roadmap changes, the "Next" column of the README's table of stages changes with it.
