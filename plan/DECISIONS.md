# Decisions

Newest last. A decision records what was chosen, why, and what would reopen it.

## Made

### D-001. Start with research notes, not code (20 Nov 2026)

The repository begins with the baseline, the designs, prior art, sources and draft specifications. Prover
code comes after a direction is chosen. Why: the cost estimates differ by orders of magnitude between
designs, and the cheap measurements that separate them need no prover code. Reopen if: never; this describes
the starting point.

### D-002. Public-bound from the first commit (20 Nov 2026)

The repository starts private and is meant to become public within about a week. Because history is kept,
every commit must already be publishable. Third-party pages, papers and data are cited, not copied; local
copies stay in the ignored `attachments/raw/`. Why: copyright, size, and no clean-up of history later.
Reopen if: the repository is to stay private for good.

### D-003. Every number carries a grade and a source (20 Nov 2026)

Measured, derived, projected or asserted, with a link and a date or commit, or a script in `model/`. Why: the
subject invites confident numbers that turn out to compare different things. Reopen if: never.

### D-004. The yardstick is the inference-proofs "cost vs serving" multiple (20 Nov 2026)

Why: it is public, precisely defined, and already carries measured figures for hand-built provers. Limit: it
is per H200 and no zkVM has a published rate on one. Reopen if: a better public yardstick appears.

### D-005. Estimates about other systems are not benchmarks of them (20 Nov 2026)

The baseline prices a workload the zkVMs were not designed for, from their published rates. Documents say so
wherever a figure could be read as a ranking. Why: fairness, and accuracy.

### D-006. First build: design 2 on GPT-2 124M (21 Nov 2026)

The first prover uses design 2 (the guest checks each matmul by random projection) on GPT-2 124M. Why: no
prover change, so it matches the thesis; the model is small and released under OpenAI's Modified MIT License; estimated compute is
under an hour of one GPU per reply (stated in dollars at a rental index until 27 Nov 2026; D-014). Architecture in `plan/ARCHITECTURE.md`, milestones in `plan/BUILD-PLAN.md`.
Reopen if: a stop rule in the build plan fires. This settles P-3 and P-5.

### D-007. First zkVM: SP1 (21 Nov 2026)

The first prover is built on SP1, at release 6.10.0 (commit `d83ed91`) until a milestone needs a newer one.
This settles P-4. Why: the reasons of `docs/04-zkvm-choice.md` (64-bit registers, address space for a whole
model, no stated limit on one execution, a published cost model, a CUDA prover), and milestone M0 passed
with nothing that argues for a switch. The evidence:

- Licence: SP1 and its GPU prover, including the prebuilt `sp1-gpu-server` binary, are "MIT OR Apache-2.0".
  Research use and publishing measurements are allowed; no clause concerns benchmarks. A reading of the
  texts, not legal advice (`research/evidence/sp1-findings.md`, section H1).
- It installs without `sudo` and its executor runs on the development machine, an arm64 Mac.
- A guest read 100 MB of input in 96 cycles, summed it and hashed it; the sum and the SHA-256 digest
  equalled the native values. A hint was passed, checked and, when wrong, rejected.
- The executor runs 6.1 x 10^7 to 1.0 x 10^8 cycles per second with gas estimation, so the cycle counts
  that milestones M2 to M4 need take minutes, not hours.

All measured on 21 Nov 2026 in SP1's local executor, except the 96 cycles, which is derived as the
difference between two measured runs; nothing was proved (`research/runs/M0-exit-test.md`).
Not covered by this decision: that SP1's GPU prover handles this workload. That is milestone M5.
Also not covered: which GPU the prover may be rented on. NVIDIA's driver licence, which the proving host
needs, limits GeForce drivers to hardware the user owns and excludes data-centre deployment (its section
2.8), and the plan assumes rented RTX 5090 cards. To be checked before M5 (`plan/ARCHITECTURE.md`, risk 5;
`research/evidence/sp1-findings.md`, section H1).
Reopen if: proving at M5 fails for a reason specific to SP1, or the plan moves to design 3
(`docs/04-zkvm-choice.md`, "What would change the choice"). ZisK remains the alternative.

Note after part A of milestone M5 (22 Nov 2026), on the two things not covered: SP1's CPU prover proved the
checked guest on a small synthetic model (`research/runs/M5-exit-test.md`); its GPU prover has still not
been run. And the check of a card against NVIDIA's driver licence was made, for an NVIDIA L40S
(`research/evidence/sp1-findings.md`, section H13); it is a reading of texts and not an approval to rent.

Note after part B of milestone M5 (23 Nov 2026), on the first of the two: SP1's GPU prover handled the short
request of this workload. It proved the checked guest on GPT-2 124M for 16 + 16 tokens, and after it for
64 + 64, on one rented L40S (`research/runs/M5-exit-test.md`, part B). Proving at M5 did not fail, so that
condition for reopening is not met. Whether it handles the request of 512 + 512 tokens is milestone M6. The
decision stands.

Note after milestone M6 (23 Nov 2026): it handled that request too. SP1's GPU prover proved the checked guest
on GPT-2 124M for 512 + 512 tokens (22,108,731,834 cycles in SP1's executor at M3), once, on one rented L40S, in 6358.076 s of proving,
at the first attempt, and the verifier accepts the proof (measured; `research/runs/M6-exit-test.md`). No limit
of SP1 was reached for this model. The decision stands.

### D-008. Integer scheme: the one of SPEC-0003, defined here (22 Nov 2026)

The first prover uses the integer forward pass of `specs/SPEC-0003-integer-gpt2.md`, semantics identifier
`intgpt2-v1`. This settles P-7. In short: int8 matrices with one scale per row; activations of up to 14 bits
with one power-of-two scale per token, set at run time; every matrix product exact in int32;
requantisation by an integer multiplication and a shift; LayerNorm with an integer square root; the
exponential and GELU as tables stored in the weights file; and the embedding matrix, which is also the
output head, stored with its mean row removed and its columns equalised.

Why not a published scheme: a short look was made (about half an hour, an estimate of the time spent, not
measured), and none of what was read could be taken whole. Each needs training or fine-tuning, or targets
another kind of model, or is not defined exactly enough to be implemented twice with the same integers
(`research/evidence/integer-schemes.md`, which says what was read and what was not). The parts of the scheme
are known techniques; none is new here.

The evidence, all from milestone M1 on GPT-2 124M (`research/runs/M1-exit-test.md`, recorded in the night
of 21 to 22 Nov 2026 on one laptop):

- Two implementations, NumPy and Rust, give the same integers: the digests of all 53,774,990 logits of the
  20 prompts are equal, and so are those of the residual stream after every half block (measured).
- Top-token agreement with the float model on the prompt set: 1,050 of 1,070 positions, 98.13 % (counts
  measured, percentage derived). A first attempt, with the embedding matrix stored like the other
  matrices, gave 855 of 1,070, 79.91 %, below the 80 % of the stop rule. The stop rule did not fire.
- The list of matrix products is the one the estimates assumed: 195,674,624 results for a request of
  512 + 512 tokens (derived, `model/m1_products.py`).

Not covered by this decision: what level of fidelity is acceptable, which is a research question
(`docs/05-open-questions.md`, Q22); how the weights are bound (P-8; SPEC-0003, section 6, keeps the
commitment in one place); and any other model. The specification is a draft that no second person has
read.

Reopen if: the guest of milestone M2 cannot run the scheme as specified at an acceptable cost in cycles; a
fidelity measure closer to the benchmark's, or a longer or different text, shows a level the research
session does not accept; a published scheme with an exact definition turns up; or the build moves to a
model that the fixed constants of SPEC-0003 do not suit.

Note after milestone M2 (22 Nov 2026), on the first of these conditions: the guest runs the scheme as
specified. On a request of 16 + 16 tokens it gives the logits of the native code bit for bit (measured),
and what the scheme adds to the matrix products, which is everything outside them, the hashing and the
loading of the weights, is 19.77 cycles per nonlinear value (derived), inside the 5 to 40 that the
estimates assume (`research/runs/M2-exit-test.md`; `docs/05-open-questions.md`, "What milestone M2
measured"). Whether that is acceptable next to the cost of the check is for milestone M3 to show. The
decision stands.

Note after milestone M3 (22 Nov 2026): the checked guest runs the same scheme with every matrix product
taken from a hint and checked. On the request of 512 + 512 tokens, 22,108,731,834 cycles (measured),
everything that is not a product is 38.08 % of the cycles, 19.08 per nonlinear value. The parts of the
check are each smaller: the pass over the weight matrices 10.63 %, the per-token sums 14.43 %, the two
attention checks 9.15 % and 7.82 % (derived, `python3 -I model/m3_checked.py`;
`research/runs/M3-exit-test.md`). The scheme's own cost is now the largest single part of design 2 on
this model. Whether to tune it is a question for the research session; the decision stands.

### D-009. Weights and hints stay bound by SHA-256 (23 Nov 2026)

This settles P-8, by the owner's decision in the session that directed the build on 23 Nov 2026. The guest
keeps SHA-256, through SP1's precompile, as built since milestone M2: for the model commitment of the
weights file, for the digest of the hints and for the challenges (`specs/SPEC-0003-integer-gpt2.md`, section 6;
`specs/SPEC-0002-checked-matmul.md`, section 6). The owner's reason: first a prover that works, and
optimisation later.

What this keeps: the guest program, its verifying key (`crates/verifier/program.txt`) and every proof made
with it, at milestones M5 and M6. What it costs is recorded below the table of pending decisions ("P-8:
what the working choice costs"): about a seventh of the cycles of design 2 and over a third of its prover
gas (derived and projected at M3). Those figures are the case for reopening it.

Reopen if: the binding is the next cost to cut, once a measurement shows how much of the proving time on a
GPU the hashing takes (`docs/05-open-questions.md`, Q3 and Q4); or a batch of requests should share the
binding of the weights. Reopened in part on 24 Nov 2026: D-011 moves the digest of the hints to
Poseidon2, if milestone M7 measures it cheaper. Changing it means a new guest program, a new
verifying key, the runs of M3 recorded again and every proof made before refused by the verifier.

### D-010. A failed check stays a panic, exit code 1 (23 Nov 2026)

This settles P-9. The owner left the choice to the recommendation of the session that directed the build,
which was to keep what is built, and accepted it on 23 Nov 2026. Every requirement of the guest, including
the checks of prover-supplied hints, ends a run it must not accept with a panic, exit code 1; SP1's exit
code 3 for a prover's bad input is not used.

Why: the verifier of milestone M5 accepts exit code 0 and no other, so it accepts the same proofs either way
(`research/evidence/sp1-findings.md`, section H11). Changing the code would change the guest program, its
key and every proof. And the panic's message names the requirement that failed, with product, block, head
and position for a failed check, which makes a refused run easy to diagnose; the tamper tests of milestone
M4 require it word for word (`crates/README.md`, "Tamper tests").

Reopen if: a verifier or an aggregation layer must tell a prover's bad input apart from a fault of the
program; or SP1 changes what it does with exit code 3.

### D-011. The digest of the hints by Poseidon2; the model commitment stays SHA-256 (24 Nov 2026)

This replaces D-009 for the digest of the hints, by the owner's decision in the session that directed the
build on 24 Nov 2026, after a comparison of the hash precompiles of SP1 6.10.0 read in its source
(`plan/BUILD-PLAN.md`, "Milestones M7 and M8"). The guest will hash the hints with SP1's Poseidon2
precompile over its field KoalaBear, and the logits digest with it too unless milestone M7 removes that
digest. The model commitment stays SHA-256 of the weights file, so that anyone can check it with
`sha256sum`; the seed and the challenge vectors stay SHA-256 (`specs/SPEC-0002-checked-matmul.md`,
section 6). The rest of D-009 holds.

Why: hashing the hints with SHA-256 is about 32 % of the prover gas of the full request (derived from the
bytes of the P-8 table below at 12.685 PGU per byte, a projection), and SP1's own cost tables, with the memory
each call touches, put a Poseidon2 call at about a seventh of the cost of SHA-256 per byte hashed (an estimate
from read values, not a measurement; `plan/BUILD-PLAN.md`, "What is known before starting"). The hints never leave the
prover, so no outside tool has to recompute their digest.

Condition: milestone M7 measures it. If Poseidon2 does not lower the gas of the full request by at least
10 % against SHA-256 over the same hints, the hints stay on SHA-256, D-009 holds whole, and the record says
why. No security claim follows: the soundness sketch of `SPEC-0002`, section 9, changes with the hash and
stays a sketch.

Reopen if: the measurement of M7 or the proving times of M8 say otherwise; or a reviewer of the soundness
argument asks for another hash.

**Measured at milestone M7, 24 Nov 2026** (`research/runs/M7-exit-test.md`; `python3 -I model/m7_guest.py`):
the condition is met. In SP1's executor, on the request of 512 + 512 tokens, the program with the digest of
the hints by Poseidon2 reported 23,956,494,510 PGU against 31,330,818,140 with SHA-256 over the same hints:
23.54 % less (derived). Keccak-256 over the same hints, measured as the plan asked, reported 30,832,432,214
PGU: 28.70 % more than Poseidon2 (derived), so nothing went back to the owner. The hints stay on Poseidon2,
and so does the digest of the logits that the guest commits as a test aid (change 2 of M7). The model
commitment, the seed and the challenges stay SHA-256. No security claim follows.

### D-012. The repository's name stays `zkvm-inference` (26 Nov 2026)

By the owner, in the session that directs the build, on 26 Nov 2026. This settles P-1. The name says what the
repository is: proofs of inference from a zkVM.

Reopen if: the name is taken in a way that confuses readers, or the project grows beyond one zkVM's programs.

### D-013. Licence: MIT OR Apache-2.0 (26 Nov 2026)

By the owner, in the same session. This settles P-2. The same choice as SP1 and most Rust crates, so the code can be
combined with theirs. Milestone M11 adds `LICENSE-MIT` and `LICENSE-APACHE` and the `license` fields of the
manifests. Third-party models and texts keep their own licences; nothing of them is redistributed today.

### D-014. No rental provider named, no dollar figure from a provider's prices (26 Nov 2026)

By the owner, in the same session, on the reading of the rental provider's terms in
`research/evidence/sp1-findings.md`, section H13: one clause on benchmarks is ambiguous for publishing a proving time
measured on a rented machine, and another restricts values derived from its prices. The decision:

- Proving and serving times stay published, as measured on "one rented NVIDIA L40S", with no provider named. They are
  measurements of this repository's own programs, not an index or a comparison of the provider's market.
- No tracked file names the rental provider. Milestone M11 rewords H13 so that the terms are summarised as "the
  rental provider's terms"; the full reading is kept outside the repository.
- No dollar figure computed from a provider's prices. The RTX 5090 rental index (from ethproofs, made from the
  offers of a rental marketplace) and the figures computed from it are replaced by GPU-hours, or by the inference-proofs
  benchmark's own reference price per H200-hour where a dollar figure is needed, cited with its release.
- History is not rewritten by this decision: M11 lists the commits that name the provider, and the owner decides.

This is a reading of texts, not legal advice. Reopen if: the provider's terms change, the provider objects, or a
lawyer reads the clause otherwise.

### D-015. A second architecture before going public; the README by stages (26 Nov 2026)

By the owner, in the same session. Before the repository goes public, milestone M10 proves Gemma 3 270M
(Google) with the same prover, so that the claim of generality is shown on two architectures. Then milestone M11 makes
the repository public-ready. In the README the work is presented as four stages (Stage 1, the whole model as code;
Stage 2, the check of the products and a fed GPU; Stage 3, an inner-product precompile; Stage 4, a tensor unit with
the weights outside the VM), each with its result; the internal milestone numbers stay in planning and records. Both
are in `plan/BUILD-PLAN.md`, "Milestone M10" and "Milestone M11".

Reopen if: M10 finds that a second architecture needs a change in the prover, the check or the verifier; that is a
finding against the claim, for the owner.

**The model, 26 Nov 2026, later the same day:** the owner chose Gemma 3 270M, for visibility, over SmolLM2-135M (the
planning session's first proposal), Qwen2.5-0.5B and Llama 3.2 1B (pull request #19, closed). Its terms of use are
gated on Hugging Face; the owner accepts them and logs in on the laptop, and the session never prints, tracks or
copies the token. A switch to another model is the owner's decision.

**During milestone M10, 26 Nov 2026.** The session that built M10 stopped three times with findings, and the owner
answered in that session:

- *The model's files.* The access form of `google/gemma-3-270m` had not been approved when the session ran. The
  owner: do not wait; take `model.safetensors` and `tokenizer.model` from the copy `unsloth/gemma-3-270m`, which has
  no form, check each one's SHA-256 against the one Hugging Face publishes for Google's repository
  (`abb58eb7...21d5` and `1299c11d...e79c`, in full in `scripts/m10-setup.sh`), and stop if either differs; check
  every value of the copy's `config.json` that is used, and build the tokenizer from `tokenizer.model` or test
  that `tokenizer.json` gives the same ids. "The Gemma terms are unchanged." Not Ollama's `gemma3:270m`, which is
  a quantised file of the instruction-tuned model. What the session did with that is in
  `research/evidence/gemma3-findings.md`, sections G1 and G4.
- *The check.* `crates/check` computed the number of hints and the sizes of the products from the first model's
  configuration, which a model with one key-value head for four query heads does not fit. The owner: no made-up
  configuration; `crates/check` may gain a constructor or a count that takes the sizes of the products from the
  model, "without changing any existing function", as long as `crates/sp1/tests/program.rs` shows GPT-2's program
  unchanged, and the addition goes into the table of what the new architecture touched. It did
  (`crates/README.md`, "A second architecture"). This is the finding that D-015 names under "Reopen if", decided in
  this way.
- *Symbolic links* for the second guest and the second build of the verifier, and *the second model in a crate of
  its own* (`crates/gemma3`) instead of in `crates/model` as the plan wrote: accepted, with a note for milestone
  M11 that the links need a git that makes symbolic links (`plan/PUBLIC-RELEASE-CHECKLIST.md`).
- *The rentals stopped.* Part B lost touch with its machine while the full request was being proved, and the
  machine was stopped by its own timer with the files on its disk; a second machine could not be reached at a
  usable speed. Asked how to go on, the owner chose to stop renting for now: the second machine given back, the first
  left stopped with its disk, part B stopped where it was and written up, and the owner decides later how the full
  request and the serving run are finished (`research/runs/M10-exit-test.md`, "Open, for the owner"). Milestone M10
  was recorded as unfinished at that point. Later the same night the owner said that M10 is to be completed and
  allowed another machine for it; a third machine was reached over the same kind of route and given back. The
  owner then had the first machine tried again for up to eight hours, with no new machine rented without asking: it
  started after 35 minutes, the proof of the full request was on its disk and was copied off and verified, and the
  serving run was made there. M10's exit test is met (`research/runs/M10-exit-test.md`).

### D-016. Both models' proofs published, as assets of a release (27 Nov 2026)

By the owner, in the session that directs the build. The README's "check a real proof yourself" offers two proofs of
the full request of 512 + 512 tokens, GPT-2 124M's from M9 and Gemma 3 270M's from M10, so that a stranger can verify
the claim of one prover under two architectures on a laptop with no GPU. They are published as assets of a GitHub
release, `v0.1.0`, at the commit where M11 is merged, and are not tracked in git: a proof verifies only against the
program that made it, and later work changes both programs, so the release ties the proofs to the code they verify
with, keeps the clone small, and needs no new GPU run each time a program changes. The Gemma proof carries no weight
(it holds the model's commitment, the request and the reply); whether a proof is a Model Derivative under the Gemma
terms is not established (`research/evidence/gemma3-findings.md`, G6), so the release notes carry the Gemma notice
beside it. Nothing else of Gemma is published. The owner creates the release; M11 prepares the files, their SHA-256,
the notes and the commands.

### D-017. Stage 2 complete before the release and going public (28 Nov 2026)

By the owner, in the session that directs the build. The order is now: M11 is merged and the repository stays
private; milestone M12 completes Stage 2 (`BUILD-PLAN.md`, "Milestone M12"); then the release `v0.1.0` is made and the
repository goes public. The owner's reasons: a public launch with Stage 2 finished, and time to know the code well
enough to answer questions about it.

- **The finish line of Stage 2** is the four items of M12: the GPU server's permit (H15), several requests in one
  proof, the order of the check's pass over a weight matrix (H16), and a control on the machine of the proofs.
  Anything new goes to the roadmap.
- **This amends D-016.** The release `v0.1.0` is made after M12, at the commit where M12 is merged, and carries M12's
  proofs of the full request for both models, not those of M9 and M10. The proofs of M9 and M10 stay records, with the
  commit whose code verifies them. The rest of D-016 holds: release assets, never tracked; the Gemma notice beside the
  Gemma proof; the owner creates the release.
- **The model commitment stays SHA-256; D-011 holds.** Poseidon2 for the commitment was considered on 28 Nov 2026
  and left out of M12, on the planning session's recommendation, which the owner accepted. Once requests are batched
  (item 2), the hash of the weights is paid once per batch, so Poseidon2 would save about one or two percent of a full
  request (estimate). `sha256sum` keeps the commitment checkable with a standard tool that is not this repository's.
  It stays on the roadmap, for later, if M12's figures show that the hash still matters.

### D-018. The README leads with the lowest multiple of each model (28 Nov 2026)

By the owner, in the build session of M12, after both full requests had been proved again on the third machine
rented for M12 (`../research/runs/M12-full-requests.md`). The first table of `README.md` shows, for each model, the proof of the
full request with the lowest multiple of serving cost: GPT-2 124M's of M9, 8.02 x 10^4, and Gemma 3 270M's of the
programs of M12 on the third machine of M12, 1.11 x 10^5. `headline` in `model/public.py` picks them.

- **What stands where.** GPT-2 124M's row is of the program before M12, and its serving run was made on another
  machine than its proof. Its newest proof, by the program of M12, has the multiple 9.32 x 10^4 on a machine that
  serves faster. By the owner's instruction in the same session, the README's first table carries no note on this:
  the README's table of every proof, under "Four stages", has the newest proof as a row and says in its notes which
  rows share a serving run made on another machine and that the newest proof of GPT-2 124M shows no gain; the full
  account is in `RESULTS.md`, `INTEGRATION.md` and the records.
- **The release is not changed by this.** `v0.1.0` carries the newest proof of each model, by the programs of M12,
  made with SP1's released GPU server: a proof verifies only against the program that made it, and M9's is refused
  by the verifiers of M12. This amends D-017 in one point: of M12's two pairs of proofs of the full request, the
  release carries the pair made with SP1 as released.

### D-019. Stage 3 next, starting with its costing (29 Nov 2026)

By the owner, in the session that directs the build, after M12 was merged (pull request #25): Stage 3 comes next, and
it starts with milestone M13 (`BUILD-PLAN.md`, "Milestone M13"), which costs one inner-product precompile in SP1,
measures the path that SP1 as released allows (its 256-bit multiply-add), changes neither guest program, needs no GPU
and spends nothing. Whether to build the precompile, in a fork of SP1, is decided on M13's result.

- **The release is not affected.** M13 changes no program, so the release `v0.1.0` carries M12's proofs as D-017 and
  D-018 have it, whenever it is made. When it is made is P-10.
- **What building it would change**, as far as the planning session read SP1's source on 29 Nov 2026 (M13 checks
  it): a new table changes SP1's machine, its map of recursion keys and the root of that map, which `sp1-verifier`
  hard-codes, so proofs made with it verify only with a fork of SP1's verifier. The README's "changes nothing in its
  zkVM, its proof system or its verifier" would no longer hold for those proofs, and every figure made with the fork
  would say so beside it, as the figures of M12's patched GPU server do.

### D-020. No inner-product table for now; the README states the projection's best case (29 Nov 2026)

By the owner, in the build session of M13, after its figures (`../research/runs/M13-exit-test.md`). This settles
P-11 with its option (b), not now: no fork of SP1 is built for Stage 3's table. The variant of M13
(`crates/check/src/wide.rs`, feature `sums-uint256`, never a recorded program) and the projection of
`model/m13_precompile.py` stay as they are.

- **Why.** On the full request a table projects at best to 1.46 and 1.38 times less prover gas, 6.38 x 10^4 and
  8.05 x 10^4 times serving on the machine of the newest proofs, against 9.32 x 10^4 and 1.11 x 10^5 and a target
  of 10^3 to 10^4 (projected); for about 6.5 to 10.5 days and 3 to 4 GPU-hours (estimates) and a fork whose
  verifier alone accepts its proofs. SP1's own 256-bit multiply-add, the path that needs no fork, costs 1.110 and
  1.087 times the prover gas (gas measured, ratios derived).
- **What the README states.** Of the projection, the best case only, by the owner's choice: 1.46 and 1.38 times
  less prover gas and 6.38 x 10^4 and 8.05 x 10^4 times serving, said to be the best case and projected, with what
  it assumes (the table's row at the lower bound the script counts, every row of memory kept, time following
  prover gas). The lines of stage 3 in `model/public.py` and the stages figure of `model/figures.py` hold it. The
  whole range, 1.17 to 1.46 and 1.15 to 1.38 times, with the pessimistic case and the ceiling, stays in
  `RESULTS.md`, `ROADMAP.md`, `../docs/02-designs.md` and the record.
- **The release is not affected.** M13 changed no program; when to make the release is P-10.
- **Reopen if:** the rest of a run shrinks so that the sums are a larger share of it (the table's gain grows as
  the other parts shrink); SP1 offers a way to add a table without a fork; or a measured result moves the
  projection.

### D-021. The README's stages and roadmap become one short section (29 Nov 2026)

By the owner, in the polish session before going public. The README's "Four stages" (a checklist, a table of
every proof of the full request with its notes, a table of M12's short proofs) and its "Roadmap" become one
section, "Where it stands, and what is next": one table of the four stages, where each stands and what is next,
and one figure, both with plain multiples (80,200x for 8.02 x 10^4).

- **What the README states now.** Stage 1's projected range; for each model its first proof of the full request
  and its lowest multiple (205,000x to 80,200x, 120,000x to 111,000x), with "one proof each, on different
  machines"; stage 3's best case (63,800x and 80,500x) with "if proving time follows prover gas"; stage 4 "not
  estimated yet". The target is written "10,000x or less", the upper end of the question's 1,000 to 10,000.
- **What left the README, by the owner's instruction.** The proofs of M12's slower machine (9.93 x 10^4 and
  1.27 x 10^5) and GPT-2 124M's newest proof (9.32 x 10^4); the earlier proofs' times; M12's short proofs, the
  patched server's 0.996 and the batches; stage 3's gas ratios. All stay in `RESULTS.md`, `INTEGRATION.md` and
  the records; `model/public.py --check` no longer requires them in the README.
- **What stays, amending D-018.** D-018 left GPT-2 124M's row of the first table without a note because the table
  of every proof said what it is. That table is gone, so one sentence under the new table says it without the
  number: GPT-2 124M's best is a proof of the program before the last changes, with its serving time measured on
  another machine, and its newest proof shows no gain.

### D-022. The README drops "Works with", "Run it", "Why you might not want this yet" and "Related work" (29 Nov 2026)

By the owner, in the same session as D-021: the four sections are not needed in the README, and the limits read
as reasons not to use the work when each is a thing not done yet. What they held that the README still needs is
said elsewhere in it: no security claim beside the check and the plan of spot checks; slow, in the story and the
table of the stages; an integer model and its fidelity, under the first table; and, as work not done yet under
the table of the stages, an outside review, zero knowledge, sampling with a temperature, GPUs other than
NVIDIA's, a listing on the benchmark and a second zkVM. The other provers are named in the story. The table of
what the second model touched stays in `ADDING-A-MODEL.md`, which `model/public.py --check` now holds to it; the
GPU-hours and "about 10^5 times serving" stay in `INTEGRATION.md`; the CPU proofs of the small synthetic models
(36.684 s and 36.611 s) in the record of M12, `../research/runs/M12-exit-test.md`.

## Pending

| Id | Decision | Options | Needed by |
|---|---|---|---|
| P-6 | Is hiding the weights in scope? | no (first version), later, or required | before any security statement |
| P-10 | Does the release `v0.1.0` and going public wait for Stage 3? | (a) no: release and go public now, M13 after; (b) after M13's estimate, which needs no GPU and changes no program (1 to 2 days); (c) after the precompile is built and proved (weeks, a fork of SP1) | before the release; the planning session recommends (b) |

P-1 (the name) and P-2 (the licence) were pending here until 26 Nov 2026 and are now D-012 and D-013.

P-11 (build the inner-product table of Stage 3 in a fork of SP1?) was pending here on 29 Nov 2026 and is now
D-020. Its options were: (a) build it: about 6.5 to 10.5 days on the laptop and 3 to 4 GPU-hours (estimates), for 1.17 to 1.46 times less prover gas on GPT-2 124M's full request and 1.15 to 1.38 on Gemma 3 270M's (projected; 1.35 and 1.28 at the lower bound if a table paid the gas the method leaves unexplained in the variant; at most about 1.62 and 1.51 with every row of memory kept), proofs that only the fork's verifier accepts, and a reviewer for the table's constraints; (b) not now: Stage 3's other items, or the models' own code between the products (36.95 % and 31.72 % of the cycles), which needs no fork; (c) not at all. SP1's own 256-bit multiply-add is no substitute: 1.110 and 1.087 times the prover gas (gas measured, ratios derived). Figures: `../research/runs/M13-exit-test.md`, "The question for the owner".

P-8 (how the hints and weights are bound) and P-9 (which exit code a failed check ends with) were pending
here until 23 Nov 2026 and are now D-009 and D-010. They were: P-8, SHA-256 as drafted, another hash SP1
accelerates, hashing 32-bit words without byte swapping, or binding the weights through the program image,
raised by M0, where SHA-256 cost 3.4 cycles but 12.7 PGU per byte (derived from a measured run;
`docs/05-open-questions.md`, Q3); P-9, a panic, exit code 1, as built for every requirement of the guest, or
SP1's exit code 3 for a prover's bad input (`halt_invalid_hint`) for the requirements that check
prover-supplied data, raised at M3 and read at M4 (`research/evidence/sp1-findings.md`, section H11;
`specs/SPEC-0002-checked-matmul.md`, section 14). The notes below are kept as their history.

### P-8: what the working choice costs (measured at milestone M3, 22 Nov 2026; kept for D-009)

The checked guest binds the weights file to the model commitment and the hints to the challenges by
SHA-256 through SP1's precompile. In SP1's executor, on GPT-2 124M (`research/runs/M3-exit-test.md`;
`python3 -I model/m3_checked.py` prints every figure):

| | Request of 16 + 16 tokens | Request of 512 + 512 tokens | Grade |
|---|---|---|---|
| bytes hashed: hints | 15,317,056 | 782,698,496 | derived from the dimensions |
| bytes hashed: weights file | 128,057,104 | 128,057,104 | measured |
| cycles: SHA-256 of the hints | 52,174,890 | 2,666,067,920 | measured |
| cycles: SHA-256 of the weights file | 436,195,654 | 436,195,654 | measured |
| the two together, share of the cycles of the run | 14.98 % | 14.03 % | derived |
| the two together, in prover gas | 1.819 x 10^9 PGU | 1.155 x 10^10 PGU | projected: 12.685 PGU per byte, the rate derived from the M0 run |
| that gas as a share of the gas the run reported | 39.91 % | 36.87 % | projected |

So the binding is about a seventh of design 2 in cycles and over a third in SP1's prover gas, on both
requests. On the short request it is the weights file that weighs, on the full one the hints. SP1 reports
gas for a whole run only, so the gas of the hashing is a projection from the M0 spike, not a measurement
of this guest; and SP1's report leaves out the initialise and finalise rows of the input, which the M0
figures put at 1.39 PGU-equivalent per byte more (`docs/05-open-questions.md`, Q3). Whether prover gas
predicts GPU time on this workload is itself open (Q4).

What was not tried: any other hash; hashing 32-bit words; binding the weights through the program image;
a commitment that lets a batch of requests share the weights. Changing the choice changes
`crates/check/src/challenge.rs`, the three places that compute the model commitment (`SPEC-0003`,
section 6) and `SPEC-0002`, section 6.

### P-8 and P-9 after part A of milestone M5 (22 Nov 2026; a note, not a decision)

Both are still pending. Part A of M5 made the command that proves and the verifier with the working
choices: SHA-256 for the hints, the challenges and the model commitment (P-8), and a panic, exit code 1,
for a failed check (P-9). The verifier accepts exit code 0 and no other, so P-9 changes nothing for it.
The program those choices give now has an identity, the hash of its verifying key in
`crates/verifier/program.txt`, and proofs of it exist, on a synthetic model
(`../research/runs/M5-exit-test.md`). Changing either choice later means a new guest program: a new
verifying key, the runs of M3 recorded again, and every proof made before refused by the verifier. If
either is to change, the cheapest time is before part B proves GPT-2 124M on the rented GPU machine.

After part B (23 Nov 2026; a note, not a decision): both are still pending. Part B was made with the working
choices and the same program, so changing either now also means that the two proofs of GPT-2 124M of part B
are refused by the new verifier and would have to be made again on a rented machine
(`../research/runs/M5-exit-test.md`, part B).

On 23 Nov 2026 the owner decided both, keeping the working choices: D-009 and D-010 above. The program of
milestones M5 and M6 is therefore the one these decisions keep.
