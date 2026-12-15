# Decisions

Newest last. A decision records what was chosen, why, and what would reopen it. Each was made by the maintainer on
the date given.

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
prover change, so it matches the thesis; the model is small and released under OpenAI's Modified MIT License;
estimated compute is under an hour of one GPU per reply (estimate). Architecture in `plan/ARCHITECTURE.md`,
milestones in `plan/BUILD-PLAN.md`. Reopen if: a stop rule in the build plan fires. This settles P-3 and P-5.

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
Not covered then: that SP1's GPU prover handles this workload, and which GPU it may be rented on (NVIDIA's
driver licence limits GeForce drivers to hardware the user owns and excludes data-centre deployment, its
section 2.8; `plan/ARCHITECTURE.md`, risk 5; `research/evidence/sp1-findings.md`, section H1).
Reopen if: proving fails for a reason specific to SP1, or the plan moves to design 3
(`docs/04-zkvm-choice.md`, "What would change the choice"). ZisK remains the alternative.

Notes since. The card was checked against NVIDIA's driver licence for an NVIDIA L40S on 22 Nov 2026
(`research/evidence/sp1-findings.md`, section H13; a reading of texts, not legal advice). SP1's CPU prover proved
the checked guest on a small synthetic model at part A of M5 (22 Nov 2026); its GPU prover proved it on GPT-2 124M
for 16 + 16 and 64 + 64 tokens at part B of M5, and for 512 + 512 tokens at M6 (22,108,731,834 cycles in SP1's
executor at M3), once, on one rented L40S, in 6358.076 s of proving, at the first attempt, and the verifier accepts
the proof (measured; `research/runs/M5-exit-test.md`, `research/runs/M6-exit-test.md`). No limit of SP1 was reached
for this model. The decision stands.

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

Reopen if: the guest cannot run the scheme as specified at an acceptable cost in cycles; a fidelity measure
closer to the benchmark's, or a longer or different text, shows a level that is not acceptable; a published
scheme with an exact definition turns up; or the build moves to a model that the fixed constants of SPEC-0003 do
not suit.

Notes since. At M2 (22 Nov 2026) the guest ran the scheme as specified: on 16 + 16 tokens it gives the logits of
the native code bit for bit (measured), and everything outside the matrix products, the hashing and the loading of
the weights included, is 19.77 cycles per nonlinear value (derived), inside the 5 to 40 that the estimates assume
(`research/runs/M2-exit-test.md`). At M3 (22 Nov 2026) the checked guest ran it with every product taken from a hint
and checked: on 512 + 512 tokens, 22,108,731,834 cycles (measured); everything that is not a product is 38.08 % of
the cycles, 19.08 per nonlinear value; the pass over the weight matrices 10.63 %, the per-token sums 14.43 %, the two
attention checks 9.15 % and 7.82 % (derived, `python3 -I model/m3_checked.py`; `research/runs/M3-exit-test.md`). The
scheme's own cost is the largest single part of design 2 on this model. The decision stands.

### D-009. Weights and hints stay bound by SHA-256 (23 Nov 2026)

This settles P-8. The guest keeps SHA-256, through SP1's precompile, as built since milestone M2: for the model
commitment of the weights file, for the digest of the hints and for the challenges
(`specs/SPEC-0003-integer-gpt2.md`, section 6; `specs/SPEC-0002-checked-matmul.md`, section 6). Why: first a prover
that works, and optimisation later.

What this keeps: the guest program, its verifying key (`crates/verifier/program.txt`) and every proof made
with it, at milestones M5 and M6. What it costs is recorded below the table of pending decisions ("P-8:
what the working choice costs"): about a seventh of the cycles of design 2 and over a third of its prover
gas (derived and projected at M3). Those figures are the case for reopening it.

Reopen if: the binding is the next cost to cut, once a measurement shows how much of the proving time on a
GPU the hashing takes (`docs/05-open-questions.md`, Q3 and Q4); or a batch of requests should share the
binding of the weights. Reopened in part on 24 Nov 2026: D-011 moves the digest of the hints to Poseidon2.
Changing it means a new guest program, a new verifying key, the runs of M3 recorded again and every proof made
before refused by the verifier.

### D-010. A failed check stays a panic, exit code 1 (23 Nov 2026)

This settles P-9, keeping what was built. Every requirement of the guest, including the checks of
prover-supplied hints, ends a run it must not accept with a panic, exit code 1; SP1's exit code 3 for a prover's
bad input is not used.

Why: the verifier of milestone M5 accepts exit code 0 and no other, so it accepts the same proofs either way
(`research/evidence/sp1-findings.md`, section H11). Changing the code would change the guest program, its
key and every proof. And the panic's message names the requirement that failed, with product, block, head
and position for a failed check, which makes a refused run easy to diagnose; the tamper tests of milestone
M4 require it word for word (`crates/README.md`, "Tamper tests").

Reopen if: a verifier or an aggregation layer must tell a prover's bad input apart from a fault of the
program; or SP1 changes what it does with exit code 3.

### D-011. The digest of the hints by Poseidon2; the model commitment stays SHA-256 (24 Nov 2026)

This replaces D-009 for the digest of the hints, after a comparison of the hash precompiles of SP1 6.10.0 read in
its source (`plan/BUILD-PLAN.md`, "Milestones M7 and M8"). The guest hashes the hints with SP1's Poseidon2
precompile over its field KoalaBear, and the logits digest with it too. The model commitment stays SHA-256 of the
weights file, so that anyone can check it with `sha256sum`; the seed and the challenge vectors stay SHA-256
(`specs/SPEC-0002-checked-matmul.md`, section 6). The rest of D-009 holds.

Why: hashing the hints with SHA-256 is about 32 % of the prover gas of the full request (derived from the
bytes of the P-8 table below at 12.685 PGU per byte, a projection), and SP1's own cost tables, with the memory
each call touches, put a Poseidon2 call at about a seventh of the cost of SHA-256 per byte hashed (an estimate
from read values, not a measurement; `plan/BUILD-PLAN.md`, "What is known before starting"). The hints never leave
the prover, so no outside tool has to recompute their digest.

Condition: milestone M7 measures it; if Poseidon2 does not lower the gas of the full request by at least 10 %
against SHA-256 over the same hints, D-009 holds whole. No security claim follows: the soundness sketch of
`SPEC-0002`, section 9, changes with the hash and stays a sketch. Reopen if: the proving times say otherwise, or a
reviewer of the soundness argument asks for another hash.

**Measured at milestone M7, 24 Nov 2026** (`research/runs/M7-exit-test.md`; `python3 -I model/m7_guest.py`):
the condition is met. In SP1's executor, on the request of 512 + 512 tokens, the program with the digest of
the hints by Poseidon2 reported 23,956,494,510 PGU against 31,330,818,140 with SHA-256 over the same hints:
23.54 % less (derived). Keccak-256 over the same hints reported 30,832,432,214 PGU: 28.70 % more than Poseidon2
(derived). The hints stay on Poseidon2, and so does the digest of the logits that the guest commits as a test aid
(change 2 of M7). The model commitment, the seed and the challenges stay SHA-256. No security claim follows.

### D-012. The repository's name stays `zkvm-inference` (26 Nov 2026)

This settles P-1. The name says what the repository is: proofs of inference from a zkVM. Reopen if: the name is
taken in a way that confuses readers, or the project grows beyond one zkVM's programs.

### D-013. Licence: MIT OR Apache-2.0 (26 Nov 2026)

This settles P-2. The same choice as SP1 and most Rust crates, so the code can be combined with theirs.
`LICENSE-MIT`, `LICENSE-APACHE` and the `license` fields of the manifests say so. Third-party models and texts keep
their own licences; nothing of them is redistributed.

### D-014. No rental provider named, no dollar figure from a provider's prices (26 Nov 2026)

On a reading of the rental provider's terms, which is kept outside the repository:

- Proving and serving times stay published, as measured on "one rented NVIDIA L40S", with no provider named. They
  are measurements of this repository's own programs, not an index or a comparison of the provider's market.
- No tracked file names the rental provider.
- No dollar figure computed from a provider's prices. The RTX 5090 rental index (from ethproofs) and the figures
  computed from it are replaced by GPU-hours, or by the inference-proofs benchmark's own reference price per
  H200-hour where a dollar figure is needed, cited with its release.
- Costs are stated in GPU-hours.

This is a reading of texts, not legal advice. Reopen if: the provider's terms change, the provider objects, or a
lawyer reads them otherwise.

### D-015. A second architecture before going public; the README by stages (26 Nov 2026)

Before the repository goes public, milestone M10 proves Gemma 3 270M (Google) with the same prover, so that the
claim of generality is shown on two architectures; then milestone M11 makes the repository ready for strangers. In
the README the work is presented as four stages (Stage 1, the whole model as code; Stage 2, the check of the
products and a fed GPU; Stage 3, an inner-product precompile; Stage 4, a tensor unit with the weights outside the
VM), each with its result; the internal milestone numbers stay in planning and records (`plan/BUILD-PLAN.md`,
"Milestone M10" and "Milestone M11").

- **The model.** Gemma 3 270M was chosen over SmolLM2-135M, Qwen2.5-0.5B and Llama 3.2 1B (pull request #19,
  closed). Its terms of use are gated on Hugging Face; no access token is printed, tracked or copied. Llama 3.2 1B
  is Meta's model, released under Meta's Llama 3.2 Community License Agreement; `scripts/m30-setup.sh` downloads it
  from Meta's repository, and whoever runs that script is bound by it.
- **The model's files.** The access form of `google/gemma-3-270m` had not been approved when M10 ran, so
  `scripts/m10-setup.sh` takes `model.safetensors` and `tokenizer.model` from the copy `unsloth/gemma-3-270m`,
  which has no form, and stops unless each one's SHA-256 is the one Hugging Face publishes for Google's repository
  (`abb58eb7...21d5` and `1299c11d...e79c`, in full in the script); every value of the copy's `config.json` that is
  used is checked, and the tokenizer is built from `tokenizer.model`. The Gemma Terms of Use
  (https://ai.google.dev/gemma/terms) apply as they do to Google's repository, and whoever runs
  `scripts/m10-setup.sh` is bound by them. Not Ollama's `gemma3:270m`, which is a quantised file of the
  instruction-tuned model (`research/evidence/gemma3-findings.md`, sections G1 and G4).
- **The check.** `crates/check` computed the number of hints and the sizes of the products from the first model's
  configuration, which a model with one key-value head for four query heads does not fit. It may gain a constructor
  or a count that takes the sizes from the model, without changing any existing function, as long as
  `crates/sp1/tests/program.rs` shows GPT-2's program unchanged, and the addition is listed in the table of what the
  new architecture touched (`crates/README.md`, "A second architecture"). This is the finding that "Reopen if"
  below names, decided in this way.
- **The code.** Symbolic links for the second guest and the second build of the verifier, which need a git that
  makes symbolic links (`BUILDING.md`), and the second model in a crate of its own (`crates/gemma3`).

Reopen if: a further architecture needs a change in the prover, the check or the verifier.

### D-016. Both models' proofs published, as assets of a release (27 Nov 2026)

The README offers two proofs of the full request of 512 + 512 tokens, one of GPT-2 124M and one of Gemma 3 270M,
so that a stranger can verify the claim of one prover under two architectures on a laptop with no GPU. They are
published as assets of a GitHub release, `v0.1.0`, and are not tracked in git: a proof verifies only against the
program that made it, and later work changes both programs, so the release ties the proofs to the code they verify
with, keeps the clone small, and needs no new GPU run each time a program changes. The Gemma proof carries no weight
(it holds the model's commitment, the request and the reply); whether a proof is a Model Derivative under the Gemma
terms is not established (`research/evidence/gemma3-findings.md`, G6), so the release notes carry the Gemma notice
beside it. Nothing else of Gemma is published. The maintainer creates the release; the repository holds the files'
SHA-256, the notes and the commands (`release/`).

### D-017. Stage 2 complete before the release and going public (28 Nov 2026)

The order: M11 is merged and the repository stays private; milestone M12 completes Stage 2 (`BUILD-PLAN.md`,
"Milestone M12"); then the release `v0.1.0` and going public. Why: a public launch with Stage 2 finished, and time
to know the code well enough to answer questions about it.

- **The finish line of Stage 2** is the four items of M12: the GPU server's permit (H15), several requests in one
  proof, the order of the check's pass over a weight matrix (H16), and a control on the machine of the proofs.
  Anything new goes to the roadmap.
- **This amends D-016.** The release carries M12's proofs of the full request for both models, not those of M9 and
  M10, which stay records, with the commit whose code verifies them.
- **The model commitment stays SHA-256; D-011 holds.** Once requests are batched, the hash of the weights is paid
  once per batch, so Poseidon2 for the commitment would save about one or two percent of a full request (estimate),
  and `sha256sum` keeps the commitment checkable with a standard tool. It stays on the roadmap.

### D-018. The README leads with the lowest multiple of each model (28 Nov 2026)

The first table of `README.md` shows, for each model, the proof of the full request with the lowest multiple of
serving cost: GPT-2 124M's of M9, 8.02 x 10^4, and Gemma 3 270M's of the programs of M12 on the third machine of
M12, 1.11 x 10^5 (`../research/runs/M12-full-requests.md`). `headline` in `model/public.py` picks them.

- **What stands where.** GPT-2 124M's row is of the program before M12, and its serving run was made on another
  machine than its proof. Its newest proof, by the program of M12, has the multiple 9.32 x 10^4 on a machine that
  serves faster. The README's first table carries no note on this; the full account is in `RESULTS.md`,
  `INTEGRATION.md` and the records (and D-021 below).
- **The release is not changed by this.** `v0.1.0` carries the newest proof of each model, by the programs of M12,
  made with SP1's released GPU server: a proof verifies only against the program that made it, and M9's is refused
  by the verifiers of M12. Of M12's two pairs of proofs of the full request, the release carries the pair made with
  SP1 as released.

### D-019. Stage 3 next, starting with its costing (29 Nov 2026)

After M12 was merged (pull request #25): milestone M13 (`BUILD-PLAN.md`, "Milestone M13") costs one inner-product
precompile in SP1 and measures the path that SP1 as released allows (its 256-bit multiply-add); it changes neither
guest program and needs no GPU. Whether to build the precompile, in a fork of SP1, is decided on M13's result.

- **The release is not affected**: M13 changes no program.
- **What building it would change**, as SP1's source was read on 29 Nov 2026 (M13 checked it): a new table changes
  SP1's machine, its map of recursion keys and the root of that map, which `sp1-verifier` hard-codes, so proofs made
  with it verify only with a fork of SP1's verifier. The README's "changes nothing in its zkVM, its proof system or
  its verifier" would no longer hold for those proofs, and every figure made with the fork would say so beside it,
  as the figures of M12's patched GPU server do.

### D-020. No inner-product table for now; the README states the projection's best case (29 Nov 2026)

After M13's figures (`../research/runs/M13-exit-test.md`). This settles P-11 with its option (b), not now: no fork
of SP1 is built for Stage 3's table. The variant of M13 (`crates/check/src/wide.rs`, feature `sums-uint256`, never a
recorded program) and the projection of `model/m13_precompile.py` stay as they are. Amended by D-023.

- **Why.** On the full request a table projects at best to 1.46 and 1.38 times less prover gas, 6.38 x 10^4 and
  8.05 x 10^4 times serving on the machine of the newest proofs, against 9.32 x 10^4 and 1.11 x 10^5 and a target
  of 10^3 to 10^4 (projected); for about 6.5 to 10.5 days and 3 to 4 GPU-hours (estimates) and a fork whose
  verifier alone accepts its proofs. SP1's own 256-bit multiply-add, the path that needs no fork, costs 1.110 and
  1.087 times the prover gas (gas measured, ratios derived).
- **What the README states.** Of the projection, the best case only: 1.46 and 1.38 times less prover gas and
  6.38 x 10^4 and 8.05 x 10^4 times serving, said to be the best case and projected, with what it assumes (the
  table's row at the lower bound the script counts, every row of memory kept, time following prover gas). The lines
  of stage 3 in `model/public.py` and the stages figure of `model/figures.py` hold it. The whole range, 1.17 to 1.46
  and 1.15 to 1.38 times, with the pessimistic case and the ceiling, stays in `RESULTS.md`, `../docs/02-designs.md`
  and the record.
- **Reopen if:** the rest of a run shrinks so that the sums are a larger share of it (the table's gain grows as
  the other parts shrink); SP1 offers a way to add a table without a fork; or a measured result moves the
  projection.

### D-021. The README's stages and roadmap become one short section (29 Nov 2026)

The README's "Four stages" (a checklist, a table of every proof of the full request with its notes, a table of
M12's short proofs) and its "Roadmap" become one section, "Where it stands, and what is next": one table of the four
stages, where each stands and what is next, and one figure, both with plain multiples (80,200x for 8.02 x 10^4).

- **What the README states now.** Stage 1's projected range; for each model its first proof of the full request
  and its lowest multiple (205,000x to 80,200x, 120,000x to 111,000x), with "one proof each, on different
  machines"; stage 3's best case (63,800x and 80,500x) with "if proving time follows prover gas"; stage 4 "not
  estimated yet". The target is written "10,000x or less", the upper end of the question's 1,000 to 10,000.
- **What left the README.** The proofs of M12's slower machine (9.93 x 10^4 and 1.27 x 10^5) and GPT-2 124M's
  newest proof (9.32 x 10^4); the earlier proofs' times; M12's short proofs, the patched server's 0.996 and the
  batches; stage 3's gas ratios. All stay in `RESULTS.md`, `INTEGRATION.md` and the records;
  `model/public.py --check` no longer requires them in the README.
- **What stays, amending D-018.** One sentence under the new table says, without the number, that GPT-2 124M's best
  is a proof of the program before the last changes, with its serving time measured on another machine, and that its
  newest proof shows no gain.

### D-022. The README drops "Works with", "Run it", "Why you might not want this yet" and "Related work" (29 Nov 2026)

The four sections are not needed in the README, and the limits read as reasons not to use the work when each is a
thing not done yet. What they held that the README still needs is said elsewhere in it: no security claim beside
the check and the plan of spot checks; slow, in the story and the table of the stages; an integer model and its
fidelity, under the first table; and, as work not done yet under the table of the stages, an outside review, zero
knowledge, sampling with a temperature, GPUs other than NVIDIA's, a listing on the benchmark and a second zkVM. The
other provers are named in the story. The table of what the second model touched stays in `ADDING-A-MODEL.md`,
which `model/public.py --check` holds to it; the GPU-hours and "about 10^5 times serving" stay in `INTEGRATION.md`;
the CPU proofs of the small synthetic models (36.684 s and 36.611 s) in the record of M12,
`../research/runs/M12-exit-test.md`.

### D-023. Release and go public first; the precompile after, in public (29 Nov 2026)

This settles P-10 with its option (a): the release `v0.1.0` and going public do not wait for Stage 3. The release
carries the two proofs of D-018 (`release/v0.1.0/SHA256SUMS`). The work on Stage 3's inner-product table follows the
release, in parallel with other items, in the public repository (`plan/ROADMAP.md`, "Next", item 2).

- **This amends D-020.** D-020's "not now" becomes "after the release". Its reasons stand as the case to be tested:
  the fork's gain is projected, not measured, and the roadmap's stop rule ends the work before any GPU run if the
  fork's executor shows less than the projection's lower end.
- **Why.** M13 changed no program, so the release's proofs and the README's figures are the same either way; the
  table is weeks of work in a fork of SP1, and doing it in public lets others read and review it as it is built.
- **Reopen if:** the release's proofs no longer verify at its tag, or a fork of SP1 turns out to be needed for
  something the release states.

Amended by D-025: the work on Stage 3's table waits as the fallback.

### D-024. A laptop test first, and how Stage 4 is built is chosen by it (7 Dec 2026)

The work after the release goes in the order below, and a test on the laptop, roadmap item 11, chooses between two
ways to build Stage 4 (`ROADMAP.md`).

- **The order.**
  1. Item 11, now: the prover gas of verifying a tensor proof inside a guest, measured in SP1's executor on the
     laptop (milestone M14, 0 GPU-hours).
  2. Then item 2, Stage 3, as D-023 has it, with item 9's note alongside it.
  3. Then Stage 4, in steps: one matrix product and one lookup; both models end to end; GPU kernels; measured on the
     benchmark's card.
  4. Then larger models, one layer per proof (item 10).
  5. Then the soundness argument, fidelity and an outside review.
- **Two ways to build Stage 4.**
  - *Build A:* design 4 as `../docs/02-designs.md` has it, tensor tables inside SP1's proof, in the fork of SP1 that
    Stage 3 starts.
  - *Build B:* a tensor proof made beside the zkVM by a prover of this project, which the guest verifies, with SP1 as
    released.

  Neither is a new idea: both are the "glue and coprocessor" pattern (`../docs/03-prior-art.md`).
- **The rule.** Item 11 derives the prover gas of verifying GPT-2 124M's full request, for each of its two opening
  costs:
  - over 10^9 PGU with both: build A;
  - under 3 x 10^8 PGU with both: build B;
  - otherwise item 9's note decides, with A and B both costed per card.
- **Why.** Build B rests on one number not measured yet, the prover gas of the verifier in the guest, and a laptop
  measures it in days. Stage 3 stays first after it: it is decided (D-023), and it is the first piece of build A.
- **Cards.** The published figures aim at the benchmark's card, one H200 with the prover bound to 15 CPUs. Daily work
  runs on an L40S bound to 15 CPUs. Other cards appear in costings only.
- **Not estimated yet:** what either build would cost per request. No security claim is made for either, and item 11
  says nothing about the soundness of any scheme.
- **Reopen if:** item 11's figure moves; Stage 4's first step finds a tensor prover too slow; or SP1 offers a way to
  verify an outside proof in its recursion.

This work was done in a private copy of the repository and published later, on the date of its merge. Amended by
D-025.

### D-025. Build B of Stage 4 first; Stage 3 and build A are the fallback (7 Dec 2026)

After milestone M14 (`../research/runs/M14-exit-test.md`). Stage 4 is built as build B of D-024, a tensor proof made
beside the zkVM by a prover of this project, which SP1's guest verifies, with SP1 as released; and it is built now,
before Stage 3.

- **This amends D-024 and D-023.** D-024 put Stage 3 second and Stage 4 third; D-023 had the work on Stage 3's table
  follow the release. Stage 4's build B now comes first, and Stage 3 waits as the fallback. The rest of both stands:
  the rule that chose between A and B, the cards, and that D-020's reasons are the case Stage 3 would test.
- **The order** (`ROADMAP.md`).
  1. Item 9, now: the design note, narrowed to build B (0 GPU-hours).
  2. B's first slice, on the laptop: one matrix product and one lookup at GPT-2 124M's shapes, proved on a CPU by
     this project's prover and verified in SP1's guest (milestone M15).
  3. Timings on a card of the kernels that the tensor prover's time rests on, which can run beside step 2.
  4. The full request of GPT-2 124M with build B, then of Gemma 3 270M; then both measured on the benchmark's card.
  5. Then, as in D-024: larger models, one layer per proof; the soundness argument, fidelity and an outside review.
- **Why.**
  - *M14 passed B's gate.* Verifying GPT-2 124M's full request in the guest costs 8.70 x 10^6 to 1.83 x 10^7 PGU with
    the two opening costs, under the 3 x 10^8 of D-024's rule (derived, `python3 -I model/m14_verifier.py`).
  - *B needs no fork.* SP1 stays as released, and so does its verifier. A table inside SP1's proof changes SP1's
    machine and the root that `sp1-verifier` hard-codes (D-019), so only a fork's verifier accepts its proofs.
  - *Stage 3 cannot reach the goal.* Its best case is 1.17 to 1.46 times less prover gas on GPT-2 124M's full
    request and 1.15 to 1.38 on Gemma 3 270M's, 63,800 and 80,500 times serving at best, against a target of 10,000
    or less (projected at M13, D-020).
  - *Stage 3's time goes to B instead:* 6.5 to 10.5 days on the laptop and 3 to 4 GPU-hours (the estimates of D-020).
- **Stage 3 and build A are the fallback.** Neither is dropped. They resume if B stops: by the stop rule below, or
  by a stop rule of one of B's items in the roadmap. Stage 3's exit test, stop rule and cap stay as they are
  (`ROADMAP.md`, item 2).
- **B's stop rule.** If timings on a card project GPT-2 124M's full request at more than 20,000 times the serving
  time on every card timed, twice the target, the result is recorded, B stops, and the work returns to Stage 3 and
  build A.
- **Three conditions build B must meet.**
  1. *Batched openings.* Every evaluation claim on a commitment is combined before one opening. With one opening a
     claim the verifier costs 4.92 x 10^9 to 9.80 x 10^9 PGU for GPT-2 124M (derived, M14).
  2. *The model commitment of Q29* (`../docs/05-open-questions.md`): a commitment of the weights fixed once per
     model. Hashing the weights file with SHA-256 in the guest for every request, as D-009's check does, costs
     1.80 x 10^9 PGU by itself for GPT-2 124M (projected, M14).
  3. *A field that holds the integer model's values exactly.* `SPEC-0003` bounds every product result only by
     2^31 - 1 in magnitude. That range is wider than the modulus of KoalaBear, 2^31 - 2^24 + 1, the field of M14's
     main figure, and other values of the models are larger still. A wrong result that differs from the true one by
     a multiple of the modulus would pass a check made in that field. The check of Stage 2 avoids this with the
     field of 2^61 - 1 (`SPEC-0002`, sections 3 and 7). Item 9's note chooses how B keeps every claimed identity
     exact over the integers.
- **Not decided here:** the field, the commitment and its parameters, how each operation is proved, and what build
  B costs per request. They are item 9's note. No security claim is made for build B, and M14 says nothing about the
  soundness of any scheme.
- **Reopen if:** B's stop rule fires; item 9's note finds no field or scheme that keeps the verifier under
  3 x 10^8 PGU while staying exact over the integers; or SP1 offers a way to verify an outside proof in its
  recursion, or to add a table without a fork.
- **Note of 8 Dec 2026, after a review of the slice as built** (`../research/log.md`, 8 Dec 2026). M14 counted a
  lookup argument by its rounds, and on that count D-024's rule chose build B; the rule and this decision stand.
  The slice's verifier pays for each instance of a lookup argument at each layer, so a full request's verifier gas
  depends on how many instances its arguments have. *Proposed the same day as a fourth condition, for the
  maintainer to take or to strike:* the verifier combines the instances of a lookup argument, so that its gas for a
  full request, derived from measured units, stays under 3 x 10^8 PGU (`../docs/05-open-questions.md`, Q35).
- **Note of 8 Dec 2026, after Q35** (`../research/runs/M15-q35-rerun.md`; `../research/log.md`, 8 Dec 2026). The
  slice's verifier now runs its lookup argument as one tree, one instance. Derived again from its measured units and
  stages (projected; `../docs/07-stage4-build-b.md`, section 4), the verifier's gas for a full request is 1.05 x
  10^8 PGU for GPT-2 124M and 1.40 x 10^8 for Gemma 3 270M in that form; in the two forms the slice's code gave
  before Q35 it is 0.57 and 1.20 of D-024's line for GPT-2 124M, 1.01 and 1.51 for Gemma 3 270M. The maintainer
  decided, the same day:
  - *The proposed fourth condition is not taken.* D-024's line does not stop roadmap items 14 and 15: the
    verifier's gas is recorded with the form of its lookup arguments.
  - *Item 14 builds the tree's form,* since Q35 worked in the slice. Had it not, item 14 would have built the better
    of the slice's two earlier forms, every side padded or boxes, and said why.
  - *Items 14 and 15 are of GPT-2 124M only.* Nothing of Gemma 3 270M is built, rented for or measured in them, and
    its program does not change; its full request follows when the maintainer says. Step 4 of the order above is
    amended so.
  - *Their cap is 10 GPU-hours, for the two together.* A local run of up to 4 hours needs no further decision.
- **Note of 8 Dec 2026, evening, after M20 and M21** (`../research/runs/M20-card.md`,
  `../research/runs/M21-card.md`; `../research/log.md`, 8 Dec 2026). GPT-2 124M's full request was proved with build
  B at 16,575 times serving on one L40S and 35,186 times on one H200, whose serving time, the benchmark's run of 9 Dec
  2026, is asserted (derived): over the goal on both, and B's stop rule not met. Two thirds of each request's time was
  work on the CPUs, and SP1's proof of the guest's run took three times what M16's projection gave it. The maintainer
  decided, the same evening:
  - *Roadmap items 16 to 19 come next, in that order:* where the card's time goes; the work on the CPUs moved onto
    the card; a smaller step for SP1; serving measured on an H200, in the last rental of that card.
  - *They are of GPT-2 124M only.* Gemma 3 270M's full request and larger models (item 10) follow when the
    maintainer says.
  - *Their cap is 4 GPU-hours, for the four together:* a ceiling, not a budget. Card rentals only, and no other paid
    service. A local run of up to 4 hours needs no further decision.
  - *B's stop rule stands,* and so does D-024's line not stopping the work: the verifier's gas is recorded with the
    form of its lookup arguments and its piece.
- **Note of 8 Dec 2026, night, after M22 to M25** (`../research/runs/M22-card.md`, `M23-card.md`, `M24-guest.md`,
  `M25-card.md`; `../research/log.md`, 8 Dec 2026). The four items are done, with 1.509 GPU-hours of the cap of 4
  (derived). GPT-2 124M's full request with build B is at 4,045 times serving on one L40S (the serving time of M12's
  third machine, another machine; the control 1.024) and at 8,325 times on one H200, where serving and proving were
  measured on one machine; over the benchmark's serving time for an H200, its run of 9 Dec 2026, which is asserted, the
  H200's is 8,085 times (derived). The tensor proof is the file M20 made, byte for byte. The whole request's verifier
  takes 159,705,017 PGU in SP1's guest with the input rows, in the form of one tree a lookup argument at a piece of 2^28
  (derived from measured gas). B's stop rule is not met. Nothing is decided by this note: what comes next, among
  the Merkle trees and the witness's cells on the card, Gemma 3 270M's full request and larger models, is the
  maintainer's to decide.
- **Note of 9 Dec 2026, after M26 and M27** (`../research/runs/M26-card.md`, `M26-h200.md`, `M27-card.md`,
  `M27-h200.md`; `../research/log.md`, 9 Dec 2026). After M25 the maintainer agreed to one more item, as it was
  put to them:
  - *Roadmap item 20 comes next:* the parts of the full request that M23 left to the machine's CPUs (the Merkle
    trees, the witness's cells with the forward pass, the products' sumchecks), GPT-2 124M only.
  - *Its ceiling is 3 GPU-hours,* a ceiling and not a budget. Card rentals only, and no other paid service.
  - *B's stop rule stands,* and the item changes neither the proof's bytes nor a guest program nor a recorded
    program.

  The item is done, with 1.948 GPU-hours of the ceiling (derived). GPT-2 124M's full request with build B is at
  2,552 times serving on one L40S (the serving time of M12's third machine, another machine; the control between
  this machine and M23's 0.953) and at 4,817 times on one H200, where serving and proving were measured on one
  machine; over the benchmark's serving time for an H200, its run of 9 Dec 2026, which is asserted, the H200's is 4,812
  times (derived). The tensor proof is the file M20 made, byte for byte. B's stop rule is not met. Nothing is decided by
  this note beyond those three lines: what comes next, among SP1's step, the trees and the cells on the card, Gemma 3
  270M's full request and larger models, is the maintainer's to decide.

This work was done in a private copy of the repository and published later, on the date of its merge.

### D-026. Build B states a conjectured soundness bound (14 Dec 2026)

Taken by the maintainer on 14 Dec 2026, as drafted on 13 Dec 2026 (P-12). Until that day nothing in `README.md`,
`SECURITY.md`, `INTEGRATION.md`, `RESULTS.md` or `docs/` quoted the bound.

- **What is decided.** Build B states one bound, for the program recorded at milestone M33, written out in
  `../research/soundness-bound-build-b.md`: for one proof of one request of 512 + 512 tokens of GPT-2 124M, Gemma 3
  270M or Llama 3.2 1B, by any classical prover that makes at most Q calls to the hash functions, the verifier
  accepts while the statement's relations or lookups do not hold for the claim, `R` and `C` with probability at most
  Q x 2^-100.25 + Q^2 x 2^-247.9 + e_SP1. Every term of the tensor proof is 2^-100.25 or smaller; the largest,
  2^-100.25, is each opening's queries (derived, `python3 -I model/soundness_bound_b.py`; the terms,
  `../research/soundness-terms-build-b.md`). e_SP1 is SP1's part as SP1 6.10.0's code states it: its queries set for
  a target of 100 bits, Q x 2^-100 in these terms, and no figure for its other rounds; build B's part and that term
  together are Q x 2^-99.12.
- **Its basis is conjectured, and every sentence that quotes it says so:** SHA-256 taken as a random oracle and SP1's
  Poseidon2 permutation as a random permutation; the proximity of Reed-Solomon codes in the unique-decoding regime,
  published theorems as soundcalc cites them, applied to build B's opening; and that build B's protocol, as
  composed, has these terms and no others, which is not established in writing. It assumes the statement's design
  (that its relations and lookups hold only for the integer model's computation), a valid weights file behind `R`
  (F5) and the reader's comparisons (F1). The bound is never called proved, and "sound" and "secure" stay unused.
- **The rules it changes.** `CLAUDE.md` said that no document "gives a security level", and `SECURITY.md` that
  "no level of security is stated for build B". A sentence quoting this bound states a conjectured level, so taking
  D-026 changes both, in the same pull request: the rule reads "No document says that the check, a digest or a
  proof is sound or secure, or gives a security level, except the conjectured bound of D-026, quoted with its basis,
  unit and adversary"; `SECURITY.md`'s sentence reads "This is not a security claim: build B states one
  conjectured bound (D-026), on a heuristic basis and with no written argument for its protocol as composed." The
  benchmark prints the publisher's words on soundness beside the row (`STANDARD.md`, section 4.2, item 19, "Stated
  security level"): that sentence is those words.
- **Where it is quoted:** one sentence in `SECURITY.md`'s section "What a proof of build B rests on", with its
  basis, unit, adversary and SP1's part and a pointer to `../research/soundness-bound-build-b.md`; and the release
  notes of a release of M33's program, the draft `../release/v0.2.0/NOTES.md`.
- **Why.** The benchmark grades a row's Integrity on a stated bound, the one for the verifier the row runs
  (`STANDARD.md` at commit `b1522422`, section 8.2); this row's reads "Not stated" today. With a proof of M33's program
  as the row's run, a conjectured bound with every stated term at 100 or more reads "Partly met", naming its failing
  conditions (the basis conjectured; SP1's other rounds not stated; the conditions shown on the row's files only once
  that proof is published); with M30's program as the run, "Not met". A stated bound moves no row's place (its
  section 9). A reader weighs a proof by what it rests on; stating the terms, their basis and what they do not cover
  lets the reader do that.
- **What it does not change.** P-6 (hiding the weights) stays open: the bound says nothing of what a proof reveals.
  The reader's duties stay (`SECURITY.md`: the description, F1; the weights file, F5), and this repository's code
  stays unaudited. M32's proofs, of M30's program, are not covered; their largest term is 2^-84.25. A quantum prover
  is not treated.
- **Reopen if:** the program changes its draws, its queries, its rate or its proofs of work; the statement changes
  (the circuit, a template or an operation, `crates/tensor/full`'s terms or its small table, a description), which
  changes the census; the request's size, or the exceptions or pieces the verifier accepts, change; a term's formula
  or a count of the census is found wrong; a reviewer finds a round the terms miss; SP1's version or parameters
  change; a written argument for the composed protocol changes the basis; or the benchmark's rules change.

### D-027. Build B is stage 3; the precompile stage is dropped; stage 4 is the next goal (14 Dec 2026)

The stages are numbered anew. The inner-product precompile in a fork of SP1, stage 3 until this day, is dropped,
and with it item 2 of `ROADMAP.md`. Build B, the tensor proof that this project's prover makes outside the zkVM and that a
program in SP1 verifies (`../docs/07-stage4-build-b.md`), becomes stage 3, done with milestones M33 and M34. Stage 4
is the next goal, in four items (`ROADMAP.md`, "Now"): a, 1,000x for GPT-2 124M's full request; b, about 100 models
through the general prover, Llama 3.1 8B first; c, a test environment in one container image, a proposal to be
confirmed; d, larger models, Llama 3.1 8B's full request across GPUs, then mixture-of-experts models.

- **This amends D-025 and D-024.** D-025 kept the precompile's stage, and build A of D-024, tensor tables inside
  SP1's proof from the same fork, as the fallback of build B. Build B did not stop, and both fall away with the
  stage. A precompile stays one way to make SP1's step cheaper (item a), not a stage.
- **Why.** Build B is built and proved for three models with SP1 as released, and needs no fork. The precompile's
  best case, projected at milestone M13, was 63,800 and 80,500 times serving (D-020, D-025).
- **The numbering.** Until 14 Dec 2026, build B was "stage 4, option B". The records, the log, the decisions above
  and the milestones keep the numbering of their dates, and no file is renamed: `../docs/07-stage4-build-b.md` keeps
  its name.
- **Reopen if:** build B stops by a stop rule of stage 4, or a precompile is wanted for SP1's step, which is then a
  way to item a, not a stage.

### D-028. The README is cut to the current design (14 Dec 2026)

The README is rewritten for a first-time reader, in short sections: what the project is; what a proof states and
what it does not, with `../SECURITY.md`; where it stands, build B's current figures of the three models, each with
its record (GPT-2 124M's of milestone M34, Gemma 3 270M's and Llama 3.2 1B's of M32); how to check a published proof
in one command; build and test; the roadmap in five lines; how to contribute; the grades; the models' terms; credit
and licence.

- **This amends D-018, D-021 and D-022.** The README no longer leads with the first design's lowest multiples, and
  no longer holds the table of the stages, its figures, the story with the other provers or the plan of spot checks.
- **Where each part went, moved and not deleted:** the first design's two rows of the first table, the target
  sentence and the stages' figures, to `../RESULTS.md`, "Status"; the table of the stages to `ROADMAP.md`, "The
  stages", which held it already; "How it works", with its two figures, to `../docs/02-designs.md`, "Design 2"; the
  sizes, digests and times of the release `v0.1.0`'s proofs to `../BUILDING.md`, "Verify the published proofs"; the
  other provers to `../docs/03-prior-art.md`, which describes them; the spot checks to `../INTEGRATION.md`, "What one
  could do with it today". The four figures stay under `../docs/figures/`, drawn by `../model/figures.py` and shown by
  the blog; `../model/public.py --check` holds each figure that left the README in the document it went to.
- **Why.** A reader meets the design that is current and its figures first; the first design is history, and its
  proofs verify at the tag `v0.1.0`. `../INTEGRATION.md` and `../ADDING-A-MODEL.md` lead with build B for the same
  reason.
- **Reopen if:** the README's sections no longer fit the work.

### D-029. One sentence states build B's level (15 Dec 2026)

Taken by the maintainer on 14 Dec 2026, written into the documents on 15 Dec 2026 with the release `v0.2.0`.

- **What is decided.** Wherever a document says what level of soundness build B states, it says it in these words,
  word for word: "Build B's stated soundness level is this conjectured bound: its basis is heuristic, and no written
  argument yet covers its protocol as composed." The sentence stands after the bound of D-026 or a pointer to it, in
  `../SECURITY.md`, `../README.md` and `../release/v0.2.0/NOTES.md`, and `../CLAUDE.md`'s rule quotes it.
- **This amends D-026**, whose sentence in `../SECURITY.md` read "This is not a security claim: build B states one
  conjectured bound (D-026), on a heuristic basis and with no written argument for its protocol as composed." The new
  sentence says the same of the bound, its basis and the missing argument, without calling a stated bound no claim.
  The bound itself, its terms, its basis, its unit and its adversary are D-026's, unchanged; nothing is called proved,
  sound or secure.
- **No grade changes.** On the benchmark's rules (`STANDARD.md` at commit `b1522422`, section 8.2), Integrity stays
  "Partly met" while the bound is conjectured. The sentence is the publisher's words on soundness that the benchmark
  prints beside a row (its section 4.2, item 19).
- **Reopen if:** a written argument covers the composed protocol, the bound changes (D-026's reopen conditions), or a
  reviewer finds the sentence reads as more than it says.

## Pending

| Id | Decision | Options | Needed by |
|---|---|---|---|
| P-6 | Is hiding the weights in scope? | no (first version), later, or required | before any security statement |

P-12 (does build B state a conjectured soundness bound?) was pending from 13 Dec 2026 and is now D-026; its options were:
yes, as drafted; yes, changed; not now.

P-1 (the name) and P-2 (the licence) were pending here until 26 Nov 2026 and are now D-012 and D-013. P-10 (does the
release wait for Stage 3?) was pending until 29 Nov 2026 and is now D-023; its options were (a) no, (b) after M13's
estimate, (c) after the precompile is built and proved.

P-11 (build the inner-product table of Stage 3 in a fork of SP1?) was pending on 29 Nov 2026 and is now D-020. Its
options were: (a) build it: about 6.5 to 10.5 days on the laptop and 3 to 4 GPU-hours (estimates), for 1.17 to 1.46
times less prover gas on GPT-2 124M's full request and 1.15 to 1.38 on Gemma 3 270M's (projected; 1.35 and 1.28 at
the lower bound if a table paid the gas the method leaves unexplained in the variant; at most about 1.62 and 1.51
with every row of memory kept), proofs that only the fork's verifier accepts, and a reviewer for the table's
constraints; (b) not now: Stage 3's other items, or the models' own code between the products (36.95 % and 31.72 %
of the cycles), which needs no fork; (c) not at all. SP1's own 256-bit multiply-add is no substitute: 1.110 and
1.087 times the prover gas (gas measured, ratios derived). Figures: `../research/runs/M13-exit-test.md`.

P-8 (how the hints and weights are bound) and P-9 (which exit code a failed check ends with) were pending
here until 23 Nov 2026 and are now D-009 and D-010. They were: P-8, SHA-256 as drafted, another hash SP1
accelerates, hashing 32-bit words without byte swapping, or binding the weights through the program image,
raised by M0, where SHA-256 cost 3.4 cycles but 12.7 PGU per byte (derived from a measured run;
`docs/05-open-questions.md`, Q3); P-9, a panic, exit code 1, as built for every requirement of the guest, or
SP1's exit code 3 for a prover's bad input (`halt_invalid_hint`) for the requirements that check
prover-supplied data, raised at M3 and read at M4 (`research/evidence/sp1-findings.md`, section H11;
`specs/SPEC-0002-checked-matmul.md`, section 14).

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
section 6) and `SPEC-0002`, section 6. The program of milestones M5 and M6 is the one D-009 and D-010 keep: changing
either then would have meant a new guest program, a new verifying key, the runs of M3 recorded again, and the proofs
of parts A and B of M5 refused by the new verifier (`../research/runs/M5-exit-test.md`).
