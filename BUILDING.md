# Building, testing and reproducing

How the repository is laid out, what to install, how to run every test, and how to reproduce every number. The
short overview is [`README.md`](README.md); every measured table is in [`RESULTS.md`](RESULTS.md); what an
operator would run is in [`INTEGRATION.md`](INTEGRATION.md), and how a model is added in
[`ADDING-A-MODEL.md`](ADDING-A-MODEL.md). Until 24 Nov 2026 these sections were part of `README.md`; they were
moved here unchanged, so records written before that date that cite `README.md`, "Set up" or "Set up, M5", mean
the sections of those names below. The work was done in numbered milestones, M0 to M37, and this file and the
records name them; the table of milestones is at the end of `RESULTS.md`.

The fastest thing to try needs none of the set-up below: `scripts/verify-release-b.sh` verifies build B's proof of
GPT-2 124M with Rust, Python 3 and curl, the asset of the release `v0.2.0` (15 Dec 2026), at that tag. The two
proofs of the first design, published with `v0.1.0`, verify with `scripts/verify-release.sh` at that tag ("Verify the
published proofs" below).

## Repository map

```
README.md        the overview: the idea, the two models proved, where it stands and what is next
RESULTS.md       every measured table, milestone by milestone
BUILDING.md      this file: layout, set-up, tests, reproducing the numbers
INTEGRATION.md   for an operator: what a proof says, the commands that prove and verify, what it cost
ADDING-A-MODEL.md  for a model author: the steps, written from what the second model took
CONTRIBUTING.md  how to report an error in a number, and what a change must come with
LICENSE-MIT, LICENSE-APACHE   the licence: either, at your option
CLAUDE.md        rules for AI coding assistants in this repository
release/         for each release, the SHA-256 of the proof files published with it and its notes; the
                 proofs themselves are not tracked
programs/        the three recorded guest programs as built, each the file its program.txt records, so that
                 crates/sp1 builds without SP1's toolchain and build B's proofs are tied to a file
                 (programs/README.md, scripts/place-programs.sh)
docs/            00 question and yardstick, 01 baseline, 02 designs, 03 prior art,
                 04 choice of zkVM, 05 open questions, 06 sources, FAQ, explainer.html;
                 docs/README.md is the research map: start there; figures/ holds the four figures of
                 the blog (README.md's until 14 Dec 2026), which model/figures.py writes
specs/           draft specifications (what a proof states; the checked matmul; the integer GPT-2; since
                 milestone M10 the integer Gemma 3, a second architecture)
plan/            roadmap (Now, Next, Later), decisions, architecture of the first prover, and a pointer
                 to the milestone plans in git
model/           the cost model: model.py (baseline), designs.py (design estimates), kernels/ (RISC-V loops),
                 m0_sp1.py (figures derived from the M0 run), m1_products.py (matrix products, weights
                 file and largest values of the integer GPT-2), m1_runs.py (figures derived from the M1
                 run), m2_guest.py (figures derived from the M2 run of the plain guest), m3_checked.py
                 (figures derived from the M3 runs of the checked guest; designs.py reads its rates
                 from there), m3_bounds.py (bounds of the sums inside the check), guest_loops.py (the
                 inner loops of the built guest, and where its code lies), m4_tamper.py (figures
                 derived from the tamper cases of M4), m5_proof.py (figures derived from proofs), serving.py
                 (the time to serve GPT-2 124M, and the multiple of serving cost of each proof), m7_guest.py
                 (cycles and prover gas of every step of M7), m10_gemma3.py (products, hints, weights file
                 and largest values of the integer Gemma 3, and the figures of its recorded runs beside
                 GPT-2's), m10_touched.py (what the second architecture touched, from git), m12_stage2.py
                 (milestone M12: one request against several in one run, the part of a run that does not
                 grow with its requests, where the cycles go, the list of part B in machine-hours, with
                 --touched what M12 touched, and with --proofs, through m12_proofs.py, the proofs of its
                 one machine: the control, the two GPU servers, a batch of eight, the full requests),
                 m13_precompile.py (milestone M13: SP1's 256-bit multiply-add in place of the check's sums,
                 and the projection for a dedicated inner-product table; with --sp1 DIR it counts SP1's key
                 files), m14_verifier.py (milestone M14: the unit costs of the pieces of a proof verifier
                 in SP1's guest, from the record of its runs, and the gas of verifying a full request of
                 each model, for two opening costs), m15_slice.py (milestone M15: build B's first slice,
                 from the record of its exit test: the CPU prover's time and memory, the guest's gas by
                 stage, its units against M14's, the prover's counts a unit of work), m17_block.py
                 (milestone M17: one block of GPT-2 124M with build B, from the record of its exit test:
                 the CPU prover's time and memory, the guest's gas by stage, the zero-checks' gas beside
                 section 4's price, the tamper cases), m18_model.py (milestone M18: a whole request of
                 GPT-2 124M with build B, 16 + 16 tokens, from the record of its exit test: the model laid
                 out at each number of positions, the CPU prover's time beside the control and its
                 memory, the guest's gas by stage, its public values against the claim encoded again,
                 the tamper cases), m24_guest.py (milestone M24: the whole request's lighter verifier
                 in SP1's guest, its gas by stage beside M19's guest on the same proofs, SP1's step
                 on the cards, the trials), m19_full.py (milestone M19: GPT-2 124M's full request with build
                 B, 512 + 512 tokens, from the record of its exit test: the model laid out, the CPU
                 prover's time by phase beside the control and the plan's projection, its memory and
                 the machine's swap-outs, the guest's gas by stage beside its projection, the public
                 values of both requests against the claim encoded again, the tamper cases), stage4_b.py
                 (roadmap item 9: build B, stage 3 since 14 Dec 2026, the bounds of every value against three fields,
                 the cells and lookups of a request, the commitment on each card, the verifier's gas
                 from M14's unit costs and again from M15's (since Q34, from the units of M15's exit
                 test run again, research/runs/M15-q34-rerun.md; since 8 Dec 2026 in three forms of
                 the lookup arguments, and since Q35 from the units and stages of the run after it,
                 research/runs/M15-q35-rerun.md, whose lookup argument is one tree), a projected time
                 on each card from the counts of M15's prover (those of the run after Q35, held to the
                 exit test's third run, research/runs/M15-review-rerun.md), and the first slice; --check holds docs/07-stage4-build-b.md to it, and the deciding figures in
                 RESULTS.md, plan/ROADMAP.md, plan/DECISIONS.md and docs/05-open-questions.md to the
                 sentences it writes), m16_cards.py (roadmap item 13: the projected time of a full
                 request on each card
                 that the bench of crates/tensor-gpu timed, from the record of its runs, M16, and the
                 GPU-hours of its rental), item14_plan.py (roadmap items 14 and 15, the plan: what the
                 prover holds for GPT-2 124M's full request, the piece of a lookup argument on each
                 machine, the laptop's proof's gas and time, the GPU-hours expected; --check holds
                 section 12 of docs/07-stage4-build-b.md to it), m20_card.py (milestones M20 and M21:
                 GPT-2 124M's full request with build B on one rented card, from the results of its
                 run: the time beside serving and the control, SP1's part, the guest's gas, the
                 GPU-hours against the cap), m22_card.py (milestone M22: where the card's time goes,
                 each phase split into the card's work, the moving of data and the host's work, from
                 the timed functions of the card's table; the GPU-hours of items 16 to 19 against
                 their cap), m23_card.py (milestone M23: the exit test with the lookups' inputs read
                 on the card beside M20's, and part by part beside M20's way on the same machine),
                 m25_h200.py (milestone M25: the full request proved and GPT-2 124M served on one
                 H200, the multiple from the two, beside the benchmark's asserted serving time and
                 M21's run), m26_card.py (milestone M26: the full request with the trees many states
                 of SP1's permutation to a call and the witness's products by crates/model's rows,
                 on one L40S and one H200, beside the exit test before it and the same machine's run
                 with the trees a state at a time; the GPU-hours of item 20 against its ceiling),
                 m27_card.py (milestone M27: the full request with the witness's cells copied a run
                 at a time, on one L40S and one H200, beside M26's exit test on a card of the same
                 kind), m28_general.py (milestone M28: GPT-2 124M through the operation library and its
                 description against the build before, time and gas, the stop rule of 5 %; R by
                 streaming at larger sizes), m29_gemma3.py (milestone M29: Gemma 3 270M through the template of the
                 rotated decoders, R by streaming, a request of 16 + 16 tokens proved, verified and its
                 tamper cases refused, its guest's gas; GPT-2 124M against M28's program, the stop rule
                 of 5 %; with --derive, the full request's peak memory derived before it is run),
                 m30_llama3.py (milestone M30: Llama 3.2 1B through the rotated template in Llama 3's
                 form, R by streaming, a request of 16 + 16 tokens with R's values read from the mapped
                 weights file, proved, verified and its tamper cases refused, its guest's gas; Gemma 3
                 270M's request with R's values from the file and laid out, one proof; GPT-2 124M against
                 M28's program, the stop rule of 5 %; with --derive, the requests' peak memory derived),
                 m32_plan.py (milestone M32, before its run: the census of the card's memory of each
                 model's full request held to what was measured, set beside an H200, and the run's
                 GPU-hours projected; with --again, the GPU-hours of that run again with M33's program,
                 projected from M32's own steps), m32_h200.py (milestone M32: GPT-2 124M, Gemma 3 270M and Llama
                 3.2 1B proved on one H200 and served there, the multiples, GPT-2 124M by M27's build on
                 the same machine, the GPU-hours), m33_fix.py (milestone M33: the build before, M33's
                 and the way of 241 queries taking turns on GPT-2 124M's request of 16 + 16 tokens, the
                 stop rule of 5 %; Gemma 3 270M's and Llama 3.2 1B's requests and tamper cases with
                 M33's build), soundness_b.py (build B's soundness terms: every error
                 term of the tensor proof of each model's full request, from a census of the statement,
                 and the largest under each way of mending it; --check holds the note's copy),
                 soundness_bound_b.py (a draft for the maintainer's decision, P-12: the conjectured
                 bound of M33's program from those terms; --check holds the draft's copy),
                 adapter_rehearsal.py (the benchmark adapter's
                 rehearsal on one H200, item 6 of the roadmap: its GPU-hours, from its record),
                 rtx_pro_6000.py (GPT-2 124M's control on one RTX PRO 6000 beside machine 3 of M12: times,
                 permits, the gate), public.py (the figures that README.md and INTEGRATION.md state, and
                 those moved out of README.md on 14 Dec 2026, each from a record) and figures.py (the four
                 figures of the blog, drawn from those)
convert/         milestone M1, Python: converter from the published GPT-2 weights to the integer weights
                 file, NumPy reference of the integer forward pass, float reference, fidelity report;
                 since M3 also the check of the matrix products a second time in Python, as a test oracle;
                 since M10 the same for Gemma 3 270M, in convert/intgpt2/gemma3/
crates/          Rust (see crates/README.md). Milestone M1: model (the integer forward pass, no_std) and
                 host (native command). Milestone M2: claim (what a run is about, as bytes), guest (the
                 SP1 program, mode plain) and sp1 (runs the guest in SP1's executor). Milestone M3: check
                 (the check of the matrix products: field, challenges, hints) and mode checked of the
                 guest. Milestone M4: the tamper cases, in host and sp1; the guest is unchanged.
                 Milestone M5: the command prove, in sp1, and verifier (verifies a proof; no weights).
                 Part B of M5 changed no program, only what one line about a mock says;
                 milestone M6 changed no program, only one doc comment in host. Milestone M7: a new
                 program (the digests by SP1's Poseidon2, in check and sp1; the code outside the
                 products tuned, in model); the native commands check, tamper and sweep moved from
                 host to sp1.
                 Milestone M10, a second architecture: gemma3 (the integer forward pass of Gemma 3),
                 guest-gemma3 (a second SP1 program) and verifier-gemma3 (the verifier's sources built
                 with that program's file); the first program is unchanged.
                 Milestone M12: both programs changed, with new files and keys. check passes over a
                 weight matrix block after block of rows; claim, check, both guests, host, sp1 and
                 verifier take a batch of requests, one or several, in one run and one proof.
                 Milestone M15, build B's first slice: tensor (its prover and its verifier, no SP1),
                 tensor-guest (an SP1 program of its own that runs that verifier) and tensor-host (the
                 command tensor); neither recorded program changed.
                 Roadmap item 13's kit: tensor-gpu, the bench of build B's passes for an NVIDIA card
                 (cuda/bench.cu), with the code it shares with the host held to crates/tensor by its
                 tests (crates/tensor-gpu/README.md); not an SP1 program.
                 Milestone M17, one block of GPT-2 124M with build B: tensor/full and tensor/full-prove
                 (its verifier and its prover, no SP1, in the workspace of tensor), tensor-full-guest
                 (an SP1 program of its own that runs that verifier) and six subcommands block-* of
                 tensor; neither recorded program changed, nor the slice's guest.
                 Milestone M18, a whole request of GPT-2 124M with build B: tensor/model and
                 tensor/model-prove (its verifier, with build B's claim, and its prover, no SP1, in the
                 workspace of tensor), tensor-model-guest (an SP1 program of its own that runs that
                 verifier) and six subcommands model-* of tensor; neither recorded program changed, nor
                 the slice's guest or the block's.
                 Milestone M19, GPT-2 124M's full request with build B: in tensor/model a domain cut
                 across lookup arguments, in tensor/model-prove the cells in files mapped into memory and
                 the commitment, the batching and the openings a column at a time; the whole model's
                 guest program changed, neither recorded program, nor the slice's guest or the block's.
                 Milestones M20 and M21, the full request on one card: tensor-card (the prover's passes
                 on an NVIDIA card, cuda/card.cu, behind the trait Engine of tensor/model-prove, with
                 a host build in C++ that its tests hold to the CPU prover word for word) and the
                 subcommands card-* of tensor; not an SP1 program.
                 Cargo.toml and Cargo.lock at the top level are the workspace of model, gemma3, claim,
                 check and host; guest, guest-gemma3, sp1, verifier, verifier-gemma3, tensor,
                 tensor-guest, tensor-full-guest, tensor-model-guest, tensor-host, tensor-gpu and
                 tensor-card are
                 workspaces of their own. guest, guest-gemma3, verifier-gemma3, tensor-guest,
                 tensor-full-guest and tensor-model-guest hold symbolic links, which the checkout must
                 keep as links
tests/           data for the tests of the integer GPT-2 and of the check: the prompt set, test vectors,
                 small synthetic models, recorded digests (since M7 also vectors/digests.txt, the digests
                 of the hints that crates/sp1 writes), the requests of the M2, M3 and M4 runs; and
                 m5/, the tests of the scripts of M5, and serving/, those of model/serving.py (see
                 tests/README.md); since M10 the same kinds of data for the second architecture, each
                 file with gemma3 in its name; since M12 seven more requests of 16 + 16 tokens and a
                 second request of 512 + 512 tokens for each model, for the batches; m13/, m14/ and
                 stage4/, the tests of model/m13_precompile.py, model/m14_verifier.py,
                 model/m15_slice.py, model/stage4_b.py, model/m16_cards.py and model/item14_plan.py;
                 m16/, the rental's
                 scripts of roadmap item 13 rehearsed with stand-ins for the card's tools
scripts/         test-all.sh runs every test; m1-exit-test.sh is the exit test of milestone M1 (the integer
                 GPT-2 124M, the NumPy and the Rust forward pass bit for bit, and its fidelity report);
                 m1-setup.sh makes the Python environment, downloads GPT-2 and converts it, m10-setup.sh
                 does the same for Gemma 3 270M, and m30-setup.sh for Llama 3.2 1B, Llama 3.1 8B or
                 Llama 3.1 8B Instruct;
                 env.sh holds the paths and checks the others share; install-protoc.sh; m5-bundle.sh,
                 m5-gpu-setup.sh and m5-gpu-run.sh are for the rented GPU machine: build B's run there
                 (m20-gpu.sh, step 2) makes SP1's set-up with them, and SP1's smallest proof of the
                 first design's guest as the machine's control; place-programs.sh checks the three
                 guest programs of programs/ against their program.txt and puts the first design's two
                 where crates/sp1's build reads them (programs/README.md); serve-gpt2.py and
                 serve-gpt2-gpu.sh measure the time to serve GPT-2 124M on a GPU machine,
                 serve-gemma3.py and serve-gemma3-gpu.sh that of Gemma 3 270M, serve-llama3.py and
                 serve-llama3-gpu.sh that of Llama 3.2 1B, serve-gpt2-dtype.py that of GPT-2 124M in a
                 dtype named (M32) and serve-ladder.py one model's at full load, the benchmark's way
                 (M34); fidelity-gate.py measures the integer GPT-2 against the benchmark's fidelity
                 check (roadmap item 4); verify-release-b.sh verifies build B's proof published with a release (the
                 two proofs of v0.1.0 verify with scripts/verify-release.sh at the tag: "Verify the
                 published proofs"). The exit tests and runs of the first design's finished milestones
                 (M0, M2 to M5, M7, M9, M10, M12 to M14), M18's exit test, spike/ and patches/ were
                 removed from main on 14 Dec 2026; they are at commit cc8f146 (research/log.md, 14 Dec
                 2026), and their records stay under research/runs/;
                 for milestone M15, m15-exit-test.sh (build B's first slice: the builds and tests of
                 crates/tensor and crates/tensor-host, R from the weights file, the proofs at 16 and
                 1,024 positions, the guest in SP1's executor, the prover's counts, the tamper cases,
                 the units, and model/m15_slice.py and model/stage4_b.py on them); for milestone M17,
                 m17-exit-test.sh (one block of GPT-2 124M with build B: the builds and tests of
                 crates/tensor and crates/tensor-host, R of block 0 from the weights file, the proofs at
                 16 and 128 positions with the machine's swap-outs around each, the guest in SP1's
                 executor, the tamper cases, and model/m17_block.py on them); for milestone M19, m19-exit-test.sh (GPT-2 124M's
                 full request with build B, 512 + 512 tokens: the same builds and tests, the control,
                 the full request at a piece of 2^25 with its cells in mapped files, what the machine
                 left free before it, its peak memory and the swap-outs, the guest in SP1's executor,
                 M18's request at a piece of 2^22 that cuts the logits, the tamper cases there, and
                 model/m19_full.py on them; since M28 it gives M28's record too, since M29 M29's, since
                 M30 M30's, since M33 M33's, and since M37 M37's); for milestone M28,
                 m28-compare.sh (the build before the library and this one taking turns on the same
                 requests: R, the requests of 16 + 16 tokens three times each, the full request once
                 each after its control, the guest's gas on each) and m28-root-scale.sh (R by streaming
                 on made-up weights files of 2^31 and 2^33 elements); for milestone M29,
                 m29-gemma3.sh (M28's build and this one taking turns on GPT-2 124M's request of 16 +
                 16 tokens, three times each, and the guest's gas of each; then Gemma 3 270M: its
                 layout, R by streaming, its request of 16 + 16 tokens at pieces of 2^22 and 2^27,
                 verified natively and in SP1's executor, its tamper cases; with `full`, its full
                 request); for milestone M30, m30-llama3.sh (the same of GPT-2 124M against M28's
                 build; then Llama 3.2 1B: its layout, R by streaming, its peak memory derived, its
                 request of 16 + 16 tokens at a piece of 2^22 with R's values read from the mapped
                 weights file, verified natively and in SP1's executor, its tamper cases; and Gemma 3
                 270M's request with R's values from the file and laid out); for milestone M31,
                 m31-llama3-8b.sh (Llama 3.1 8B on a rented CPU machine with much memory, Linux
                 only, one stage at a time: its conversion, its fidelity, crates/llama3's replies
                 beside it, the census of its requests' memory, Llama 3.2 1B's census against
                 M32's, the disk of the witness's files, and its request of 16 + 16 tokens with R,
                 the guest and the tamper cases; the stage tamper, the cases alone, on macOS too)
                 with m31-measure.py (a command's peak memory, its own and its mapped files' pages
                 and the swap, read from /proc); for milestone M33,
                 m33-fix.sh (the build before, M33's and the way of 241 queries taking turns on GPT-2
                 124M's request of 16 + 16 tokens, three times each, and the guest's gas of each; then
                 Gemma 3 270M's and Llama 3.2 1B's requests of 16 + 16 tokens with M33's build,
                 verified natively and in SP1's executor, and their tamper cases); for milestone M37,
                 m37-layout.sh (M33's build, the build with RMSNorm's quotient alone and M37's: the
                 layouts of the four descriptions, at 2^0 to 2^20 exceptions too; GPT-2 124M's request
                 of 16 + 16 tokens three times each, the builds taking turns; Gemma 3 270M's and Llama
                 3.2 1B's once each; each verified natively and in SP1's executor; and the two rotated
                 models' tamper cases with M37's build); for roadmap item 13,
                 m16-local.sh (the kit's checks on this machine: the tests of crates/tensor-gpu, clang's
                 syntax check of the card's code, the projection's tests, the rental's script
                 rehearsed with stand-ins), m16-paths.sh (the files that go to a rented machine, and
                 no other), m16-bundle.sh (packs them; with --with-sp1 the bundle of M5 for SP1's
                 smallest proof, without the documents and the records) and m16-gpu.sh (on the card:
                 the bench built, checked and timed; with --with-sp1 the smallest proof); for roadmap
                 items 14 and 15, m20-local.sh (the kit's checks on this machine: the host's passes of
                 crates/tensor-card against the CPU prover, clang's syntax check of the card's code,
                 the figures' tests, the rental's script rehearsed with stand-ins), m20-paths.sh (the
                 files that go to a rented machine, and no other), m20-bundle.sh (packs them with the
                 three guest program files and the bundle of M5) and m20-gpu.sh (on the card: SP1's
                 set-up and the control, the card's check, the full request, SP1's proof of its
                 verifier); for milestones M32 and M34, m32-gpu.sh (build B's three models on one H200,
                 each served on the same machine) and m34-gpu.sh (GPT-2 124M alone, served in 32-bit
                 floats)
research/        log of what was done, evidence files with quotes from primary sources, and runs/,
                 the transcripts of milestone exit tests and of the serving run
attachments/     local copies of fetched pages and the downloaded files of GPT-2 and of Gemma 3; not
                 tracked (see attachments/README.md)
out/             what the converter and the exit tests write, the integer weights file, the hints of mode
                 checked, the proofs and the bundle for the GPU machine included; not tracked. The tamper
                 tests write no changed weights or hints to disk: they make them in memory
```

## Set up

The cost model needs only Python 3. The provers and the integer models need more; everything installs
without `sudo`.

| Need | For | How |
|---|---|---|
| Python 3 | the cost model | any recent version; the scripts use only the standard library |
| Rust, with `rustup` | all Rust code | https://rustup.rs ; SP1 6.10.0 needs Rust 1.91.1 or newer |
| SP1 toolchain 6.10.0 | the guest of `crates/guest` and `crates/sp1`, which runs and proves it; `crates/tensor-host`, which builds the guests of `crates/tensor-guest`, `crates/tensor-full-guest` and `crates/tensor-model-guest`. Not for `crates/verifier`; not for `crates/sp1` either when it is built with the tracked programs (`programs/README.md`) | `curl -L https://sp1up.succinct.xyz \| bash`, then `sp1up --version v6.10.0` |
| `protoc` | building SP1's crates, for `crates/sp1` and `crates/tensor-host` | `scripts/install-protoc.sh`, or any `protoc` on your `PATH` |
| `uv` | the Python environment of `convert/` | https://docs.astral.sh/uv/getting-started/installation/ |
| Python environment, GPT-2 124M, the integer weights file | the integer GPT-2 | `scripts/m1-setup.sh`; with `--env-only` it makes the environment with NumPy alone, which is enough for `scripts/test-all.sh --quick` |
| Gemma 3 270M, its integer weights file | the second architecture (milestone M10); not needed for `scripts/test-all.sh --quick` | `scripts/m10-setup.sh`, after reading the paragraph on it below: the model has its own terms |
| Llama 3.2 1B, its integer weights file | `scripts/m30-llama3.sh` (milestone M30), `scripts/m33-fix.sh` (milestone M33) and `scripts/m37-layout.sh` (milestone M37) only; not needed for `scripts/test-all.sh` | `scripts/m30-setup.sh`, after reading the paragraph on it below: the model has its own terms, and Meta's repository hands its files out only to a login whose request Meta has accepted |
| Llama 3.1 8B, its integer weights file | `scripts/m31-llama3-8b.sh` (milestone M31) only, on a machine with much memory but for its stage `tamper`; not needed for `scripts/test-all.sh` | `scripts/m30-setup.sh 8b`, after reading the paragraph on it below: the model has its own terms, and Meta's repository hands its files out only to a login whose request Meta has accepted |
| Llama 3.1 8B Instruct, its integer weights file | the inference-proofs benchmark's rung of Llama 3.1 8B (milestone M44); not needed for `scripts/test-all.sh` | `scripts/m30-setup.sh 8b-instruct`, after reading the paragraph on it below: the model has its own terms; its files come without a login from the copy that the benchmark pins, each held to the benchmark's size and SHA-256 |
| A git that keeps symbolic links | `crates/guest`, `crates/guest-gemma3`, `crates/verifier-gemma3` | the default on macOS and Linux; on Windows see below |

**Symbolic links, and Windows.** `crates/guest`, `crates/guest-gemma3` and `crates/verifier-gemma3` reach other
crates and source files through symbolic links, which git stores as links. They keep each guest program the
same file in every checkout (`crates/README.md`, "The guest program and the folder of the checkout"). On macOS
and Linux a clone has them. On Windows git makes them only if `core.symlinks` is true and the user may create
links (Developer Mode, or an elevated shell): `git clone -c core.symlinks=true ...`. Without them those three
folders do not build, and that includes both verifiers' second build and the script that verifies the published
proofs. WSL is the other way. Nothing here was built or run on Windows: the code is tested on macOS (arm64)
and, for proving on a GPU, on Linux (x86-64) only.

What the SP1 installer does, as read before running it (details in `research/evidence/sp1-findings.md`,
section H2): the first command puts the `sp1up` script in `~/.sp1/bin` and adds that folder to your shell
profile, which a shell that does not read the profile will not see: the scripts of this repository add
the folder themselves (`scripts/env.sh`), and for commands typed by hand in such a shell
`source scripts/env.sh` does the same; `sp1up` downloads `cargo-prove` (49 MB on disk) and a Rust toolchain with the RISC-V target (1.0 GB,
linked into `rustup` as `succinct`). 1.3 GB under `~/.sp1` in all. Read the scripts yourself before piping
them into a shell. `scripts/install-protoc.sh` downloads `protoc` 29.4 (8.4 MB unpacked) from the protobuf
project's release page into `.tools/` inside this checkout and checks its SHA-256. The sizes were measured
on the development machine (`research/runs/M0-exit-test.md`, section 2); all but the first are as `du`
prints them, in powers of 1024.

What `scripts/m1-setup.sh` does (it says so at its top; read it first). It has `uv` build `convert/.venv`
from `convert/uv.lock`: NumPy, and for the float reference PyTorch, transformers and safetensors, 780M in
all as `du` prints it. It downloads GPT-2 124M from Hugging Face (`openai-community/gpt2`, at a pinned
revision) into the ignored `attachments/raw/gpt2/`: `model.safetensors`, 548,105,171 bytes, `config.json`
and the tokenizer files, anonymously, each checked against a SHA-256 written in the script. Then it
converts the weights into `out/gpt2-int.bin`, 128,057,104 bytes, also ignored. In the recorded run it took
64 s, download included (`research/runs/M1-exit-test.md`, section 1; all measured there). `uv` keeps the
packages it downloads in its own cache outside the checkout.

GPT-2 is released by OpenAI under its "Modified MIT License"
(https://github.com/openai/gpt-2/blob/9b63575ef42771a015060c964af2c3da4cf7c8ab/LICENSE). What this
repository tracks of it, and what it does not:

| | |
|---|---|
| Not tracked | GPT-2's weights; its vocabulary files; the integer weights file the converter makes from the weights; the output of the float reference; the hints of mode checked, which are the results of the model's matrix products; the proofs of GPT-2 124M of milestones M5 and M6 and the files of the GPU machine, which are kept outside git |
| Tracked: SHA-256 digests | of the downloaded files (`scripts/m1-setup.sh`); of the integer weights file, and of the converted model's logits and top tokens on the 20 prompts and on the 1,024-token sequence (`tests/expected/`, and the transcripts); of its logits on the request of the M2 exit test (`research/runs/M2-exit-test.md`); of its logits and of its hints on the requests of milestone M3, with the seeds derived from them (`research/runs/M3-exit-test.md`); of its hints on the request of milestone M4 (`research/runs/M4-exit-test.md`); of the proofs of milestone M5, of the hints they were made with and of the logits (`research/runs/M5-exit-test.md`, part B); of the proof of milestone M6, of the other files of its run, of its hints, of its logits and of the bundle it was made from (`research/runs/M6-exit-test.md`) |
| Tracked: reply token ids | the greedy replies of 16 tokens that the converted GPT-2 124M wrote to the 20 prompts, as token ids (`tests/expected/gpt2-int.greedy.txt`), its greedy reply of 16 tokens to the first 16 tokens of the first prompt (`tests/requests/gpt2-16x16.txt`), and its greedy reply of 512 tokens to the first 512 tokens of the 1,024-token sequence (`tests/requests/gpt2-512x512.txt`). The transcript of milestone M5, part B, has the 16 + 16 request a second time, as the public values of the proof in hexadecimal, and in the same way the request of 64 + 64 tokens: the first 64 tokens of the 1,024-token sequence and the model's greedy reply of 64 tokens to them, which no request file here has. The transcript of milestone M6 has the request of 512 + 512 tokens a second time, as the public values of its proof in hexadecimal. This is content created with GPT-2 |
| Tracked: token ids of this repository's own text | what GPT-2's tokenizer gives for the prompts and the calibration text, both written here (`tests/prompts/`, `convert/calibration/`, and the prompts of the two files in `tests/requests/`) |
| Tracked: counts | what the transcripts report about runs of the model, such as the agreeing positions of the fidelity report (`research/runs/M1-exit-test.md`) and the cycle counts of the guest and the number of attention weights that were zero (`research/runs/M2-exit-test.md`, `research/runs/M3-exit-test.md`) |
| Tracked: single token ids of the model | in the transcript of the tamper tests, the token the converted GPT-2 124M would write first to a prompt with one changed token, and the changed token ids themselves (`research/runs/M4-exit-test.md`). The first is content created with GPT-2, like the replies above |

The converter uses floating point, so another machine may write a weights file that differs from the
recorded one in a few integers; the tests then still compare the two implementations on that file
(`specs/SPEC-0003-integer-gpt2.md`, section 8).

**Gemma 3 270M (milestone M10).** What `scripts/m10-setup.sh` does (it says so at its top; read it first).
It adds SentencePiece to `convert/.venv`. It downloads the model's files into the ignored
`attachments/raw/gemma3/`, each checked against a size and a hash written in the script:
`model.safetensors`, 536,223,056 bytes, `tokenizer.model`, and the configuration and tokenizer files that
the float reference reads. Then it converts the weights into `out/gemma3-int.bin`, 273,120,524 bytes, also
ignored, and prints its SHA-256, the model commitment.

The model is Google's, released under the **Gemma Terms of Use** (https://ai.google.dev/gemma/terms), with
the Gemma Prohibited Use Policy (https://ai.google.dev/gemma/prohibited_use_policy). **Whoever runs the script
downloads the model and is bound by those terms**, whichever source the files come from: the terms cover the
model "regardless of the source that you obtained it from" (section 1.1(c), quoted). The script has two
sources and says which one it used:

1. **Google's repository on Hugging Face, `google/gemma-3-270m`**, which hands its files out behind a form.
   If you have accepted the form on the model's page and logged in on this machine
   (`convert/.venv/bin/hf auth login`, after a first run of the script has made the environment), the script
   takes all seven files from there, with your login. It never reads, prints or stores a token. Each file is
   held to what Hugging Face publishes for that repository at the pinned revision.
2. **A copy that has no form, `unsloth/gemma-3-270m`**, at a pinned revision, without a token, when Google's
   repository does not hand the files out. Its weights and its `tokenizer.model` are Google's files byte for
   byte: their SHA-256 are the ones that Hugging Face publishes for Google's repository, which the script asks
   for without a token. Google's `config.json` is made again from the copy's and has the git blob id published
   for it. The copy's other tokenizer files are not Google's bytes; the float reference alone reads them, and
   they are held to the token ids that `tokenizer.model` gives.

**Every record in this repository was made from the second source**, the copy: the project's access to
Google's repository was pending when the model was added (decided on 26 Nov 2026,
`plan/DECISIONS.md`, D-015) and still pending on 27 Nov 2026. The first source was written at milestone M11.
What was tried of it is that the script falls back when Google's repository refuses, that it stops when told
to use that source alone, and that it stops on a file that is not the published one; a download from Google's
repository that succeeds was not tried (`research/runs/M11-exit-test.md`). `M10_SOURCE=google` or
`M10_SOURCE=copy` in front of the command takes one source only. What the model's files say, and what the
terms ask of this repository, with short quotations: `research/evidence/gemma3-findings.md`.

**Llama 3.2 1B and Llama 3.1 8B (milestones M30 and M31).** What `scripts/m30-setup.sh` does (it says so at its
top; read it first). It downloads the model's files from Meta's repository on Hugging Face at a pinned revision,
`meta-llama/Llama-3.2-1B` (or with `8b`, `meta-llama/Llama-3.1-8B`), into the ignored `attachments/raw/llama3-1b/`
(or `llama3-8b/`), each held to what Hugging Face publishes for that repository at that revision; it checks the
tracked token ids against the model's tokenizer; and it converts the weights into `out/llama3-1b-int.bin`,
1,239,057,356 bytes (or `out/llama3-8b-int.bin`, 8,038,383,436 bytes), ignored, and prints its SHA-256, the model
commitment. Llama 3.1 8B's float model takes about 32 GB in float32, more than the laptop's memory, and the witness of
its full request 352 GB: its milestone, M31, ran on a rented machine with 755 GiB (`scripts/m31-llama3-8b.sh`), but
for its tamper cases, which ran on the laptop. The models are
Meta's, released under Meta's Llama 3.2 and Llama 3.1 Community License Agreements, each with Meta's acceptable use
policy; **whoever runs the script downloads the model and is bound by them**. Meta's repositories hand their files out
only to a Hugging Face login whose request Meta has accepted (the form on the model's page, then
`convert/.venv/bin/hf auth login`); the script uses that login and never reads, prints or stores a token. It takes
the files from Meta's repositories only, never from a copy: if the repository does not hand them out, it stops.

**Llama 3.1 8B Instruct (milestone M44)**, the model of the inference-proofs benchmark's rung of Llama 3.1 8B, is the
one exception, approved by the maintainer on 21 Dec 2026. `scripts/m30-setup.sh 8b-instruct` downloads it without a
login or a token from the copy that the benchmark pins, `unsloth/Llama-3.1-8B-Instruct` at revision
`4699cc75b550f9c6f3173fb80f4703b62d946aa5`, into the ignored `attachments/raw/llama3-8b-instruct/`, and stops unless
each of its ten files has the size and SHA-256 that the benchmark's workload `l1-l31-8b-p512-o512` lists (at the
benchmark's commit `195e539`); it checks the tracked token ids against the copy's tokenizer and converts the weights
into `out/llama3-8b-instruct-int.bin`, 8,038,383,436 bytes, ignored. Its four weight files and their index are, byte
for byte, those of Meta's `meta-llama/Llama-3.1-8B-Instruct` at revision `0e9e39f2` (Hugging Face's listing, 20 Dec
2026). It is Meta's model, released under Meta's Llama 3.1 Community License Agreement with Meta's acceptable use
policy; **whoever runs the script downloads the model and is bound by them**. Nothing else is taken from a copy.

What is tracked of Gemma 3 270M and what is not follows the table above for GPT-2: no weights, no
tokenizer or configuration file, no integer weights file, no hints and no proof; tracked are SHA-256
digests, token ids of this repository's own texts as the model's tokenizer gives them, the greedy replies
that the converted model wrote (`tests/expected/gemma3-int.greedy.txt`, `tests/requests/gemma3-*.txt`), and
counts in the transcripts.

No GPU, Docker or account is needed. The set-up above was tested on arm64 macOS only; on Linux the PyTorch
package is much larger, which was not tried. The builds that prove on a GPU ran on x86-64 Linux ("Set up, M5").

## Verify the published proofs

**Build B's proof.** The release `v0.2.0` (15 Dec 2026) carries one more proof (`release/v0.2.0/NOTES.md`): SP1's
compressed proof that build B's guest verified a tensor proof of GPT-2 124M's full request, the same request of 512 +
512 tokens, made on one H200 in milestone M34 (`research/runs/M34-h200.md`) with the program recorded on 13 Dec 2026.
The script downloads it from the release and checks its SHA-256 against `release/v0.2.0/SHA256SUMS` before it
verifies. Since milestone M37 (18 Dec 2026, `research/runs/M37-general.md`) `main` records another program, whose
verifier refuses this proof as another program's: run the script at the tag.

```
git checkout v0.2.0
scripts/verify-release-b.sh          # needs Rust, Python 3 and curl; no GPU, no weights, no SP1 toolchain, no protoc
```

It takes the file from the ignored `out/release-v0.2.0/` or downloads it, holds it to `release/v0.2.0/SHA256SUMS`,
builds `crates/tensor-model-verifier`, verifies the proof against the tracked request, the root `R` of the weights
that the repository records and GPT-2 124M's description, and requires nine changed cases to be refused, each for its
reason: changed copies of the proof and of the request, the proof with another `R`, and the proof read against
another model's description. Its last line is `BUILD B'S PROOF VERIFIED, 9 CHANGED CASES REFUSED`. The verifier
compares the public values in order: the claim, then `C`, 32 bytes, which it reports, then the SHA-256 of the model's
description, which the proof does not tie to `R` and which a reader must compare (`SPEC-0001`, section 10). Until 13
Dec 2026 the draft named M27's proof, of the program recorded on 9 Dec 2026, whose public values end with GPT-2 124M's
nine sizes: the verifier of `main` refuses it as another program's, and it verifies at commit `a7ec9be` with that
commit's script. On the development laptop, an Apple M4 Pro, the verifier took 0.03 s of wall clock on M34's proof in
each of three runs after its first (measured; `research/runs/M34-h200.md`). A copy of the file put into
`out/release-v0.2.0/` under the release's name is taken from there.

**The first design's two proofs, of `v0.1.0`.** Two proofs of the full request of 512 + 512 tokens are published
with the release `v0.1.0`, one of GPT-2 124M and one of Gemma 3 270M, as assets of the release and not in git
(`plan/DECISIONS.md`, D-016). They are proofs of the first design's guest programs, and they still verify from the
tag: a proof verifies only against the guest program that made it, so check out the tag first. The script is at the
tag; it was removed from `main` on 14 Dec 2026, with the first design's finished runs (`research/log.md`, 14 Dec
2026), and is also at commit `cc8f146`.

```
git checkout v0.1.0
scripts/verify-release.sh            # needs Rust, Python 3 and curl; no GPU, no weights, no SP1 toolchain
```

It downloads the two files into the ignored `out/release-v0.1.0/` (or takes them from there), holds each to
`release/v0.1.0/SHA256SUMS`, builds the two verifiers, verifies each proof against the request and the model
commitment that the repository records, and requires ten changed copies of each to be refused. Its last line
is `BOTH PROOFS VERIFIED, 10 CHANGED CASES REFUSED FOR EACH`. Measured in a fresh clone on an Apple M4 Pro
laptop, one run, with the Rust crates already downloaded (`research/runs/M12-full-requests.md`, section 15;
the newest proof of each model, by the programs of milestone M12, which the release holds):

| | GPT-2 124M | Gemma 3 270M |
|---|---|---|
| Building the verifier | 19.86 s | 17.23 s |
| Verifying the proof, the first run of the newly built command | 0.36 s | 0.36 s |
| The whole script, both models | 39.51 s | |

The two proofs, 1,276,763 bytes and 1,276,765 bytes, have these SHA-256 (`release/v0.1.0/SHA256SUMS`):

```
9b636aebcd9208aa7aec76850eccae609689b89a5ed6b8aad7bf29b92b2e7e85  gpt2-124m-512x512.proof
e4ef2bc879fbcaf3aca70e2c137fe5aa87ae9e0d83d37d842488f2160ee3c1c5  gemma3-270m-512x512.proof
```

The changed copies change one thing at a time (a prompt token, a reply token, the model commitment, one bit of the
proof), and each must be refused for its reason. The Gemma proof holds none of the model's weights; its notice is in
`release/v0.1.0/NOTES.md`. Until 14 Dec 2026 this paragraph and the table above stood in the README too.

The two proofs were made with SP1 as released. Two more of the same requests and programs, made with a patched
build of SP1's GPU server (the patch of `patches/`, at the tag and at commit `cc8f146`), which is not SP1's code and which Succinct Labs has not reviewed (the
zkVM, its proof system and its verifier are SP1's own), are accepted by the same verifiers
(`research/runs/M12-exit-test.md`, section 16: 39.69 s for the whole script). The proofs that this section
named until milestone M12, those of M9 and
M10, verify with the code of commit `69d6616` (`research/runs/M11-exit-test.md`, section 2, has their times).

`VERIFIED` means that SP1's verifier accepts the proof for the recorded program and that the public values are
the claim. No security claim follows.

### Set up, M5

**On this machine** nothing more is needed for part A. To make a small proof and verify it by hand, after
`cargo build --release` at the top level, in `crates/sp1` and in `crates/verifier` (the builds of
`scripts/m5-exit-test.sh`, which is at commit `cc8f146`):

```
mkdir -p out/m5
target/release/intgpt2 make-request --weights tests/fixtures/synth-c.bin --tokens tests/fixtures/synth-c.tokens.txt --id s0 --prompt 4 --new 5 > out/m5/synth-c-4x5.txt
target/release/intgpt2 witness --weights tests/fixtures/synth-c.bin --request out/m5/synth-c-4x5.txt --out out/m5/hints-synth-c-4x5.bin
export SP1_WORKER_NUM_CORE_WORKERS=1 SP1_WORKER_NUM_RECURSION_PROVER_WORKERS=1 SP1_WORKER_NUM_RECURSION_EXECUTOR_WORKERS=1
export SP1_WORKER_NUM_PREPARE_REDUCE_WORKERS=1 SP1_WORKER_NUM_SPLICING_WORKERS=1 SP1_WORKER_NUM_SETUP_WORKERS=1
crates/sp1/target/release/intgpt2-sp1 prove --weights tests/fixtures/synth-c.bin --request out/m5/synth-c-4x5.txt --hints out/m5/hints-synth-c-4x5.bin --proof out/m5/synth-c.proof
crates/verifier/target/release/intgpt2-verify --proof out/m5/synth-c.proof --request out/m5/synth-c-4x5.txt --commitment d1746cf45f7bc55e4facb84f45323ebcf0dfe666a4449f7faff7a51b2661e1d4
```

The variables give SP1 one worker of each kind, as in the recorded run, to keep the memory down; what SP1's
defaults take was not recorded. The recorded run held the prover under `scripts/m5-guard.sh 1200 17`, which stopped
a command past 1,200 s or 17 GiB of resident memory (at commit `cc8f146`).

**For the rented GPU machine** (part B; renting one needs a stated cost in GPU-hours and a decision first) there
are three scripts. Since M20 build B's run on a card (`scripts/m20-gpu.sh`, step 2) uses them too, for SP1's set-up
and for the machine's control, SP1's smallest proof of the first design's guest. M9's driver of its runs,
`scripts/m9-gpu-runs.sh`, and M10's, `scripts/m10-gpu-runs.sh`, are at commit `cc8f146`. None of them contacts a provider; renting the machine, copying the files to it and
destroying it afterwards is not done by them. They ran there on 22 Nov 2026, as
`research/runs/M5-exit-test.md`, part B, records: the set-up, then a run of the smallest proof and the request
of 16 + 16 tokens, and a run of the smallest proof and the request of 64 + 64 tokens; and on 23 Nov 2026, as
`research/runs/M6-exit-test.md` records, the set-up and a run of the smallest proof and the request of
512 + 512 tokens; and on 24 Nov 2026, as `research/runs/M8-exit-test.md` records, with the program of M7, the
set-up and two runs with `--log`: the smallest proof and 16 + 16 tokens, then the smallest proof and 512 + 512.
The last column says what was not tried there.

| Script | What it does | Needs | What was not tried |
|---|---|---|---|
| `scripts/m5-bundle.sh [16x16] [64x64] [512x512]`, here | packs `git archive HEAD`, the integer weights file, the guest program file, the requests with their hints and a `SHA256SUMS` into `out/m5/m5-bundle.tar`; no `.git`, no owner names, nothing secret. The weights file and the hints are derived from GPT-2 and are not published: the bundle is for the machine the owner rents | `scripts/m1-setup.sh`, a build of `crates/sp1`, no uncommitted changes | nothing: for the runs on the GPU machine it packed the requests of 16 + 16 and 64 + 64 tokens, and for that of M6 the request of 512 + 512 tokens alone (a tar of 915,578,880 bytes, made again from its commit with the same SHA-256; `research/runs/M6-exit-test.md`); here all three at once (a tar of 995,532,800 bytes in 10.53 s, checksums OK; measured, part B, section B6) |
| `scripts/m5-gpu-setup.sh FOLDER`, on the machine, from the unpacked bundle | prints `nvidia-smi`, `uname` and `lscpu`; refuses a GeForce or Titan card, less than 24,000 MiB, a CUDA version below 12.8, or less than 4 GiB of `/dev/shm` (start the container with a larger one: `--shm-size`); installs apt packages, Rust 1.99.0 and `protoc`; fetches SP1's GPU server and, if missing, NVIDIA's CUDA runtime library, each checked by SHA-256; builds `crates/sp1` with the feature `cuda` around the guest file of the bundle, and `crates/verifier`; requires the program and its verifying key, computed there, to be the recorded ones | Ubuntu 22.04 or 24.04 on x86-64, root inside the container, an NVIDIA driver, network, about 20 GB of disk (an estimate) | Ubuntu 22.04; another card than an L40S, of which the decisions were tried on made-up `nvidia-smi` output; a system with `rustup` or `libcudart.so.12` already there |
| `scripts/m5-gpu-run.sh [16x16 or 64x64 or 512x512 or smallest] [--cap-hours H] [--foreground] [--log]`, and since M9 `[--label NAME] [--env NAME=VALUE]... [--cpus N] [--skip-smallest]`, on the machine | goes to the background with `nohup`; makes the smallest proof (the checked guest on `synth-c`), then the proof of the request, with SP1's CUDA prover; a proof that fails within two minutes is tried again, up to three times in all, with a GPU server started beforehand; verifies each with `intgpt2-verify` on the same machine, against the model commitment the repository records; stops everything after H hours (3 by default); samples GPU memory and the resident memory of the GPU server every 5 seconds into a file, since M8 with the CPU use and since M9 with the time and the container's CPU time and throttling; ends with a `RUN`, a `SAMPLES` and a `RESULT prove` line for each proof. Since M9 a run can set variables for the proving command, which SP1's GPU server inherits, and a limit on its CPUs (`taskset`), and prints them in its `RUN` lines; the lines of SP1's log at level debug stay in the file of the proof's output. Its files carry the time of the start, so a later run overwrites none | `scripts/m5-gpu-setup.sh` | with the CUDA prover: a second try with a GPU server started beforehand, because each proof was made at the first; the time cap and a refused proof. The request of 512 + 512 tokens ran there at M6, inside the cap of 3 hours. The second try, the cap and a refused proof were tried here with stand-ins (`tests/m5/test_scripts.py`) |

```
# here
scripts/m5-bundle.sh
# on the rented GPU machine, with m5-bundle.tar copied to it
tar xf m5-bundle.tar && cd m5-bundle && sha256sum -c SHA256SUMS
tar xf repo.tar && cd zkvm-inference
scripts/m5-gpu-setup.sh .. 2>&1 | tee ../m5-gpu-setup.txt
scripts/m5-gpu-run.sh                  # prints the name of its log; follow it with tail -f
# copy out/m5/gpu-* and m5-gpu-setup.txt off the machine before it is destroyed
# here, with a proof that was copied off (needs Rust and Python 3 only)
python3 -I model/m5_proof.py out/m5/gpu/gpu-run-16x16-TIME.log out/m5/gpu/gpu-16x16-TIME.samples.csv
```

The proofs of part B were verified here, and changed copies of them refused, by `scripts/m5-gpu-verify.sh PROOF
[REQUEST]` with `tests/m5/change.py`, at commit `cc8f146`.

The last command needs the files of a run on a GPU machine, which are not tracked: the recorded proof of
16 + 16 tokens has 1,272,787 bytes and the SHA-256 `f344aeb4...d8bf`, the one of 64 + 64 tokens 1,273,171
bytes and `deb1b758...296c` (both in full in `research/runs/M5-exit-test.md`, part B), the one of 512 + 512
tokens of milestone M6 1,276,755 bytes and `00c8c139...8aa6` (in full, with the other nine files of that run,
in `research/runs/M6-exit-test.md`), and they are kept outside git. To verify the second with `scripts/m5-gpu-verify.sh` (at commit `cc8f146`), its request, `tests/requests/gpt2-64x64.txt` (tracked since the proof made after
milestone M8), is given as second argument; section B9 there has the command that made it. The logs and the tables of samples of the two runs are in the transcript, so
`python3 -I model/m5_proof.py` without arguments derives the same figures.

### Set up, M16 (roadmap item 13; run on 7 Dec 2026)

It ran once on one L40S and once on one H200, on 7 Dec 2026, from commit `2cfe47c`
([`research/runs/M16-cards.md`](research/runs/M16-cards.md), with the commands as run). **On this machine**,
`scripts/m16-local.sh` (clang and Rust; no model). Then `scripts/m16-bundle.sh --with-sp1` for each card: SP1's smallest
proof is Q28 on the H200, and on the L40S the control of the projection (`model/m16_cards.py`). It needs what
`scripts/m5-bundle.sh` needs: `scripts/m1-setup.sh`, and `crates/sp1` built. Without `--with-sp1` the bundle holds the
bench alone, and the projection of that card has no control. It writes `out/m16/m16-bundle.tar`. The bundle holds the
files the run reads (`scripts/m16-paths.sh`) and no document, plan, record or log of this repository.

**On the rented machine:** one card, at least 15 CPUs, NVIDIA's driver and the CUDA toolkit 12.8 or later with nvcc
and cuBLAS (an image of CUDA made for building has them; the script installs nothing of NVIDIA's); with `--with-sp1`
also what `scripts/m5-gpu-setup.sh` asks for (above, "Set up, M5"). Then:

```
tar xf m16-bundle.tar && cd m16-bundle && bash m16-gpu.sh [--with-sp1]
```

It goes to the background, writes `m16-gpu.log`, and after each step `m16-results.tar`, which the laptop copies.
It stops before any time is taken if `bench check` fails. The log's last line is `M16 GPU DONE` or
`M16 GPU STOPPED: ...`, however the run ends. The cap of GPU-hours is the maintainer's: 2 for item 13, of which M16
used 0.576 (derived from its record; `plan/ROADMAP.md`, item 13).

### Set up, M20 and M21 (roadmap items 14 and 15)

GPT-2 124M's full request proved with build B on one rented card: one L40S for M20, one H200 for M21 (the plan is
section 12 of [`docs/07-stage4-build-b.md`](docs/07-stage4-build-b.md)). **On this machine**, `scripts/m20-local.sh`
(clang, Rust and Python; where `out/gpt2-int.bin` exists, from `scripts/m1-setup.sh`, it also holds the card's passes
to the CPU prover on GPT-2's request of 16 + 16 tokens, about 4 minutes). Then `scripts/m20-bundle.sh`: it needs what
`scripts/m5-bundle.sh` needs (`scripts/m1-setup.sh`, and `crates/sp1` built), builds `crates/tensor-host` with its
three guest programs, rehearses the machine's build from the bundle's archive alone, offline (`crates/tensor-host`
with the host's build of the card's passes and `crates/tensor-card`'s tests, in `out/m20/rehearsal/`, a few
minutes), and writes `out/m20/m20-bundle.tar`. The bundle holds the files the run reads
(`scripts/m20-paths.sh`), the three guest program files with the line of the whole request's verifier
(`programs.txt`), and the bundle of `scripts/m5-bundle.sh` (SP1's set-up, the control and the integer weights file);
no document, plan, record or log of this repository.

**On the rented machine:** one card, an L40S or an H200; at least 15 CPUs, 60 GiB of memory and 40 GiB of free disk;
NVIDIA's driver and the CUDA toolkit 12.8 or later with nvcc (an image of CUDA made for building has them; the script
installs nothing of NVIDIA's); and what `scripts/m5-gpu-setup.sh` asks for (above, "Set up, M5"). Then:

```
tar xf m20-bundle.tar && cd m20-bundle && bash m20-gpu.sh [--cpus 15] [--piece 28]
```

It goes to the background, writes `m20-gpu.log`, and after each step `m20-results.tar`, which the laptop copies. Its
steps: the bundle's SHA-256s; the card, and the card's code built once by nvcc for it, so that an error of the
compiler stops the run before the set-up; the CPUs, the memory and the disk; SP1's set-up and the control, SP1's smallest
compressed proof, through M5's scripts; the command `tensor` built with the card's passes (nvcc, for the card's compute
capability), SP1's build reading the bundle's three guest program files; the card's check, its passes against the CPU
prover word for word; the full request at a piece of 2^28 on 15 CPUs; SP1's compressed proof of the whole request's
verifier on the card; and SP1's verifier on the machine's CPU. It stops before any time is taken if the card's check
fails. The log's last line is `M20 GPU DONE` or `M20 GPU STOPPED: ...`, however the run ends.

**On this machine again**, with `tensor` built with the feature `card-host` (`(cd crates/tensor-host && cargo build
--release --locked --features card-host)`), on the files of the results: `tensor card-sp1-verify out/gpt2-int.bin
full.claim full.proof full.sp1`, SP1 6.10.0's verifier on the proof made on the card; `tensor model-root
out/gpt2-int.bin`; and `tensor model-guest out/gpt2-int.bin full.claim full.proof`, the whole request's verifier in
SP1's executor, for its gas. The record is written from the results and these lines (`research/runs/M20-card.md` for
the L40S, `M21-card.md` for the H200), and `python3 -I model/m20_card.py` derives its figures and the GPU-hours. The
cap of GPU-hours is the maintainer's: 10 for items 14 and 15 together (`plan/ROADMAP.md`).

**Where the time goes (milestone M22, roadmap item 16).** `bash m20-gpu.sh --time` adds step 7 on the card's
machine: the request proved three times more, in M20's way (`tensor card-prove ... host`), in M20's way with every
function of the card's table timed (`host profile`), and with the lookups' inputs read on the card and the timers
(`card profile`), each proof compared with the exit test's byte for byte. The record is
`research/runs/M22-card.md`, and `python3 -I model/m22_card.py` splits each phase and derives the GPU-hours of items
16 to 19 against their cap of 4. The same run is the exit test of milestone M23 (roadmap item 17): since M22
`tensor card-prove` reads the lookups' inputs on the card unless it is given `host`, and
`python3 -I model/m23_card.py` sets the exit test beside M20's and, part by part, beside the run `host`
(`research/runs/M23-card.md`).

**Serving on the proving machine (milestone M25, roadmap item 19).** After `M20 GPU DONE` on an H200, with SP1's GPU
server stopped, `scripts/serve-gpt2-gpu.sh` and `scripts/serve-gpt2.py` are copied to the machine and run as root in
a folder of their own (`bash serve-gpt2-gpu.sh`: vLLM 0.11.0 from PyPI, GPT-2 124M without any token; M25's run
of it is dated in its record). The record `research/runs/M25-card.md` holds the card's run, the laptop's commands, the serving run's
`run.log` and its samples of `nvidia-smi`; `python3 -I model/m25_h200.py` derives the multiple from the two.

**The trees and the witness's products (milestone M26, roadmap item 20).** Since M26 `m20-gpu.sh` builds `tensor`
for the machine's own CPU (`RUSTFLAGS="-C target-cpu=native"`, on the line `BUILD` of `build.txt`), so that SP1's
field has its packed form there and `tensor card-prove` makes the Merkle trees many states of the permutation to a
call; the machine builds no guest, and the three guest programs are the bundle's files. `bash m20-gpu.sh --trees`
adds one run to step 7: the request proved once more with the trees a state at a time (`tensor card-prove ...
single`), its proof compared with the exit test's byte for byte. The records are `research/runs/M26-card.md` (one
L40S) and `M26-h200.md` (one H200, with the serving run of M25's kind after the proofs);
`python3 -I model/m26_card.py [RECORD]` derives their figures. On a laptop, `tensor model-witness WEIGHTS REQUEST`
makes the witness alone and prints the time of each part. Milestone M27, the second part of the item, ran
`bash m20-gpu.sh` without an option on one L40S and one H200 (`research/runs/M27-card.md`, `M27-h200.md`, the H200
with the serving run); `python3 -I model/m27_card.py [RECORD]` sets each beside M26's.

**Three models on one H200 (milestone M32, roadmap item 23, stage 2b).** Since M32 `tensor card-prove`, `card-sp1-prove`
and `card-sp1-verify` take any model a description names, as `tensor model-prove` does: the integer model by the weights
file's magic, `R`'s values read from the mapped file above 2^30 bytes, the saved `R` beside the file, the model's
description from `DESCRIPTION`. **On this machine**, with `tensor` built with the feature `card-host`: `tensor
model-memory WEIGHTS REQUEST PIECE [STORE]` counts the bytes the card engine's buffers would hold at each phase of a
request's proof (`python3 -I model/m32_plan.py` sets each model's peak beside the H200's memory, and projects the run's
GPU-hours); each model's request of 16 + 16 tokens is proved by `tensor model-prove` and by `tensor card-prove` at a
piece of 2^22, the two proofs the same bytes. `scripts/m20-bundle.sh` then packs this commit's bundle, which holds
`m32-gpu.sh`; a second bundle is packed by the same script at commit `a7ec9be` (M27's build), in a worktree of its own
with `out/gpt2-int.bin` copied in. **On the rented H200** (180 GiB of memory and 150 GiB of free disk), beside the
unpacked bundle, a folder of inputs: M27's bundle, the integer weights files of Gemma 3 270M and Llama 3.2 1B, the
laptop's proofs of 16 + 16 tokens, and the files vLLM loads for those two models, copied from the laptop (no token on
the machine), with a `SHA256SUMS` over them all. Then:

```
cd m20-bundle && bash m32-gpu.sh --inputs DIR
```

It runs this commit's `m20-gpu.sh` for GPT-2 124M, then commits `R` with `tensor model-root` and proves the request of
16 + 16 tokens on the machine's CPU and with the card's passes, each the laptop's proof byte for byte; then M27's
`m20-gpu.sh` from the second bundle; then GPT-2 124M served in 32-bit floats and in bfloat16; then, for Gemma 3 270M and
Llama 3.2 1B, `R`, the request of 16 + 16 tokens with the card's passes against the laptop's proof (the run stops before
any time is taken if they differ), the full request under `/usr/bin/time -v`, SP1's compressed proof on the card, SP1's
verifier, and the model served. It writes `m32-gpu.log`, and after each step `m32-results.tar`; the file `BUSY` is there
while a measured step runs. The record is `research/runs/M32-h200.md`; `python3 -I model/m32_h200.py` derives its
figures and refuses a record whose figures do not hold together.

**GPT-2 124M alone on one H200 (milestone M34).** `scripts/m34-gpu.sh` is M32's run for GPT-2 124M alone, with the
program the checkout records (M33's when it ran, M37's on `main` since 18 Dec 2026), without M27's build and the two
other models, and with GPT-2 124M served in 32-bit floats the way of the inference-proofs benchmark (its
`STANDARD.md`, section 4.5: vLLM 0.32.0's image by its digest, the engine's defaults and four options, and the ladder
of concurrency that `scripts/serve-ladder.py` serves). **On this machine**, `scripts/m20-bundle.sh` packs this
commit's bundle, which holds both scripts, and `python3 -I model/m32_plan.py --m34` projects the run's GPU-hours.
**On the rented H200**, after `tar xf m20-bundle.tar`:

```
cd m20-bundle && bash m34-gpu.sh
```

By default (the maintainer's choice of 13 Dec 2026) it runs this commit's `m20-gpu.sh --check gpt2`, whose card check
runs GPT-2's three tests of `crates/tensor-card` alone (the two engine tests of GPT-2's template, and the relations of
GPT-2's kinds) and stops before any time is taken unless each ran and passed; then it fetches GPT-2 124M's files at the
revision of `research/runs/serving-time.md` (no token) and serves them in 32-bit floats. `--serve bfloat16,float32`
serves in bfloat16 too, as M32 did; `--check all` runs every test of the check; `--extra --inputs DIR` commits `R` and
proves the request of 16 + 16 tokens on the machine's CPU and with the card's passes, each the laptop's proof byte for
byte (DIR holds that proof and its claim, with a `SHA256SUMS`). It writes `m34-gpu.log`, and after each step
`m34-results.tar`; the file `BUSY` is there while a measured step runs. The record is `research/runs/M34-h200.md`;
`python3 -I model/m34_h200.py` derives its figures and refuses a record whose figures do not hold together. Its
ladder's top rung, 2,048 requests at once, did not run there: vLLM 0.32.0 takes at most 1,024 prompts in one request,
and `scripts/serve-ladder.py` sends each batch as one.

**The trees and the witness on the card (milestone M36).** `scripts/m36-bundle.sh REQUESTS` packs the working folder's
files into `out/m36/m36-bundle.tar`; REQUESTS is a folder with five request files, `request-0.txt` to
`request-4.txt`, and `expected.txt`, the SHA-256 of each one's tensor proof. It needs no commit: the line CODE gives the
SHA-256 of the list of the files packed, and `scripts/m36-bundle.sh --list` prints it again for any checkout. **On the
rented machine**, after `tar xf m36-bundle.tar`:

```
cd m36-bundle && bash m36-gpu.sh check      # the card's tests, then request 0 with the switches on and off
cd m36-bundle && bash m36-gpu.sh session    # the trees' and the witness's tests, the session of five both ways, the ladder
```

Either stops before any time is taken if a check fails, and holds every tensor proof to `expected.txt`. The log is
`m36-gpu.log`, the results `m36-results.tar`. `check` was never run to its end in one go: its whole proofs take more
than 25 minutes on an L40S (`research/runs/M36-card.md`). The records are `research/runs/M36-card.md` and
`research/runs/M36-h200.md`; `python3 -I model/m36_h200.py` derives their figures and refuses a record whose figures do
not hold together. On the laptop, with the host's build of the passes: `cargo test --release` in `crates/tensor-card`
(`tests/trees.rs`, `tests/witness.rs`, `tests/engine.rs`) and `cargo test --release --features card-host --test trees`
in `crates/tensor-host`.

**The card's memory by form (milestone M38, first part).** The card's engine can hold every cell of a request at its
class by form (a byte, two, four or a whole word, by its kind and column: `crates/tensor/model-prove/src/widths.rs`),
`R` as its int8 entries and a side table, and make the request's columns again where the batching and the openings
read them (`Memory::All` in `crates/tensor-card`); the switch `CARD_MEMORY` of the second part turns it on. On the
laptop: `cargo test --release` in `crates/tensor-card` holds its proofs to the CPU prover's (`tests/engine.rs`, the
way "the memory of M38"), and `tests/classes.rs` and `tests/rows.rs` its classes and `R`'s rows. `tensor
model-memory-form TOKENS REPLY PIECE [all|N]` counts what the engine's buffers hold at once, phase by phase, from the description `DESCRIPTION`
names and the request's size alone (no weights; `CARD_WITNESS`, `CARD_TREES` and `LOG_E` as the run would set them).
`scripts/m38-census.sh crates/tensor-host/target/release/tensor` runs it on the four models' descriptions and the
engine's own count beside it (`research/runs/M38-census.md`); `python3 -I model/m38_census.py` derives the figures.

**N blocks held, and the switch (milestone M38, second part).** The engine can also hold N of GPT-2's blocks at once
and make each other block again where a pass reads it (`Memory::Blocks` in `crates/tensor-card`, with the witness made
by the card's table). `CARD_MEMORY=all` or `CARD_MEMORY=N` switches the memory of M38 on for `tensor card-prove` and
`tensor card-session`; `off`, the default, keeps M36's engine, and N needs GPT-2's template, `CARD_WITNESS=card` and
fewer blocks than the model has. The line `card_memory` gives each block's makings. On the laptop, `cargo test
--release` in `crates/tensor-card` holds the proofs at 2 blocks and at 1 to the CPU prover's (`tests/engine.rs`), every
block made again to the CPU's cell for cell (`tests/witness.rs`) and the batching to the CPU's (`tests/batching.rs`);
in `crates/tensor-host`, `cargo test --release --features card-host --test session -- --ignored --exact
the_session_holds_the_memory_of_m38` runs a session at `all` and at 2 blocks with SP1's CPU prover (915 s on the
laptop, with the variables of SP1's workers that the file's header gives). The run on a rented card is `scripts/m38-gpu.sh`, packed by `scripts/m38-bundle.sh REQUESTS` (`REQUESTS`: M35's five
request files, not tracked); `python3 -I model/m38_plan.py` gives its GPU-hours, projected. It ran on 18 Dec 2026 on
two H200s, one after the other (`research/runs/M38-h200.md`): the card's check, GPT-2 124M's request of 16 + 16 tokens
six times and three sessions of M35's five requests, with M36's switches, `all` and 2 blocks, every proof the first
session's byte for byte; `python3 -I model/m38_h200.py` derives the figures and refuses a record whose figures do not
hold together.

**The witness of Llama 3's form on the card (milestone M39).** The card's table can also make the witness of Llama 3's
form of the rotated template, a block at a time (`crates/tensor-card/include/card/lwitness.cuh`, `src/lwitness.rs`),
its products by int8 products: an operand that is not int8 is cut into pieces of 7 bits, each pair of pieces is one
product with 32-bit sums (cuBLAS's on a card, a loop on the host), and the pieces' sums are added with their shifts in
64 bits; `python3 -I model/m39_int8.py` derives that no sum reaches 2^31 at any size the statement takes.
`CARD_WITNESS=card` turns it on for Llama 3's form as for GPT-2's template, and with it `CARD_MEMORY=all` and
`CARD_MEMORY=N` hold Llama's blocks as they hold GPT-2's; Gemma 3's form keeps the CPUs' witness, and the setting N
refuses it. On the laptop, `cargo test --release` in `crates/tensor-card` holds every part of the witness to the
CPU's, value for value (`tests/witness.rs`), the proofs to the CPU prover's in every way of the engine
(`tests/engine.rs`) and the pieces' products to plain integer products on every product shape of Llama 3.2 1B and
Llama 3.1 8B (`tests/gemm.rs`); `scripts/m39-laptop.sh crates/tensor-host/target/release/tensor` runs them timed, with
Llama 3.2 1B's request of 16 + 16 tokens and the census (`research/runs/M39-laptop.md`). The run on a rented card is
`scripts/m39-gpu.sh`, packed by `scripts/m39-bundle.sh`; `python3 -I model/m39_plan.py` gives its GPU-hours,
projected.

**R's copy once a session, and SP1 beside the next tensor proof (milestone M43).** Under `CARD_MEMORY=all` or N a
session makes `R`'s copy on the card once and hands it from each request's engine to the next; the copy is packed on
the host's threads and sent as bytes. `CARD_SP1=overlap` makes request k's SP1 proof while the card makes request
k + 1's tensor proof. On the laptop, `cargo test --release --test rcopy` in `crates/tensor-card` holds the copy to the
table's pack byte for byte and a session's proofs through one copy to the CPU prover's;
`cargo test --release --features card-host --test session --test order` in `crates/tensor-host` holds every order and
memory setting of a session to `card-prove`'s bytes with SP1's prover `mock` (no SP1 proof is made), and the census's
`overlap`. `python3 -I model/m43_plan.py` derives the plan's figures from `research/runs/M43-h200.md`. The run on a
rented card is `scripts/m43-gpu.sh` (its functions in `scripts/m43-session.sh`), packed by `scripts/m43-bundle.sh`:
GPT-2 124M's and Llama 3.1 8B's sessions of five requests of 512 + 512 tokens with both, each tensor proof and claim
held to those of milestone M42's run as soon as it is made, and Llama 3.1 8B's session with A alone only where its
session with both fails by itself; `python3 -I model/m43_plan.py` gives its GPU-hours, projected, and
`python3 -I tests/m20/test_m43.py` rehearses it with stand-ins. It ran on 20 Dec 2026: `python3 -I model/m43_h200.py`
derives its figures from the lines the record copies.

## Build B: prove a request and check its proof

Build B is built for GPT-2 124M only. Three ways in, from the cheapest; none needs the first design's set-up beyond
`scripts/m1-setup.sh`.

1. **Check the published proof:** `scripts/verify-release-b.sh` ("Verify the published proofs", above).
2. **Prove on the laptop's CPU:** `scripts/m19-exit-test.sh`, after `scripts/m1-setup.sh`, with SP1's toolchain and
   protoc for `crates/tensor-host` (above, "Set up"). It proves GPT-2 124M's full request with the CPU prover at a
   piece of 2^25 (the card's runs use 2^28, so the proofs differ), verifies the tensor proof natively and in SP1's
   executor, and runs the tamper cases; it makes no SP1 proof. It needs free disk space for its mapped files, and takes long: `research/runs/M19-full.md` gives both.
3. **Prove on one NVIDIA card:** `scripts/m20-bundle.sh` on the laptop, then `m20-gpu.sh` on a machine with one L40S
   or H200 ("Set up, M20 and M21", above). It makes the tensor proof on the card and SP1's compressed proof of the
   guest's run, `full.sp1`, and checks both there; the laptop then checks them again (the section "The laptop" of
   `research/runs/M27-h200.md`).

To check a proof of build B as a stranger would, with nothing but the proof, the request and `R`:

```
cargo build --release --locked --manifest-path crates/tensor-model-verifier/Cargo.toml
crates/tensor-model-verifier/target/release/tensor-model-verify --proof full.sp1 --request tests/requests/gpt2-512x512.txt --root R
```

`R` is what `tensor model-root out/gpt2-int.bin` prints, and what the records give in their line
`RESULT model_root`. The verifier prints `VERIFIED` only after the public values are the claim, `C` and the SHA-256
of the model's description (GPT-2 124M's, `descriptions/gpt2-124m.txt`, unless `--description FILE` names another;
until milestone M28, the nine sizes). `tensor card-sp1-verify` (`crates/tensor-host`), which the records use, needs
the weights file, and prints SP1's verdict before it compares the public values
(`research/review-2026-12-09-verifier.md`, F8): read its line `public_values_equal_claim_C_description` (until M28
`public_values_equal_claim_C_sizes`) too, or use `tensor-model-verify`.

## Run the tests

```
scripts/test-all.sh            # every test in the repository, in 13 steps
scripts/test-all.sh --quick    # the same without the exit tests of M1, M15, M17 and M19 (steps 10 to 13)
scripts/m1-exit-test.sh        # the exit test of milestone M1 on its own
scripts/m15-exit-test.sh       # the exit test of milestone M15 on its own: build B's first slice, proved on the CPU and verified natively and in SP1's executor; its tamper cases and units (132 s once built, research/runs/M15-exit-test.md; run again after Q34 in 151 s, research/runs/M15-q34-rerun.md, and a third time with two more tests in 203 s, research/runs/M15-review-rerun.md; needs scripts/m1-setup.sh)
scripts/m17-exit-test.sh       # the exit test of milestone M17 on its own: one block of GPT-2 124M with build B at 16 and 128 positions, proved on the CPU and verified natively and in SP1's executor; its tamper cases; the zero-checks' gas beside section 4's price (about 4 min once built, research/runs/M17-block.md; needs scripts/m1-setup.sh)
scripts/m19-exit-test.sh       # the exit test of milestone M19 on its own: GPT-2 124M's full request with build B, 512 + 512 tokens, proved on the CPU at a piece of 2^25 with its cells in mapped files and verified natively and in SP1's executor, its peak memory and the machine's swap-outs; M18's request at a piece of 2^22 and the tamper cases there; beside the control of M15's slice at 1,024 positions (about 55 min once built, the full request about 35 of them, research/runs/M19-full.md; needs scripts/m1-setup.sh, about 32 GB free on disk for the mapped files, and the machine's other programs closed: the exit test fails at a page swapped out)
scripts/m20-local.sh           # roadmap items 14 and 15's kit on this machine: crates/tensor-card's host passes against the CPU prover (with GPT-2's request of 16 + 16 tokens where out/gpt2-int.bin exists, about 4 min), clang's syntax check of cuda/card.cu, the figures' tests, the rental's script rehearsed with stand-ins (needs clang)
scripts/m16-local.sh           # roadmap item 13's kit on this machine: crates/tensor-gpu's host code against the CPU prover, clang's syntax check of cuda/bench.cu, the projection's tests, the rental's script rehearsed with stand-ins for the card's tools (seconds once built; needs clang and no model)
scripts/m28-compare.sh BEFORE AFTER  # milestone M28's stop rule: two builds of `tensor` taking turns on the same requests, R in memory against R by streaming, the time and the guest's gas of each (4,603 s in research/runs/M28-compare.md, once built; BEFORE is commit a7ec9be's build, the script's comments say how)
scripts/m28-root-scale.sh      # milestone M28: R by streaming on made-up weights files of GPT-2's decoder of 2^31 and 2^33 elements, their time and peak memory (743 s in research/runs/M28-compare.md; 9.6 GB of files in out/m28/scale/, removed at the end)
scripts/m30-setup.sh [1b|8b|8b-instruct]  # milestones M30, M31 and M44: Llama 3.2 1B (or Llama 3.1 8B) from Meta's repository, or Llama 3.1 8B Instruct from the copy that the inference-proofs benchmark pins, each file held to the benchmark's size and SHA-256; its token ids checked, its integer weights file; the model has its own terms ("Set up")
scripts/m30-llama3.sh BEFORE AFTER  # milestone M30: GPT-2 124M against M28's build as in M29, then Llama 3.2 1B's R, its request of 16 + 16 tokens with R's values from the mapped file, its guest and its tamper cases, and Gemma 3 270M's request with R's values from the file and laid out (research/runs/M30-llama3.md)
scripts/m31-llama3-8b.sh STAGE [TENSOR]  # milestone M31, on a Linux machine with much memory: Llama 3.1 8B's conversion, fidelity, crates/llama3's replies beside it, the census of its requests' memory and Llama 3.2 1B's, the disk of the witness, its request of 16 + 16 tokens with R, the guest and the tamper cases; one stage a call, convert, fidelity, agree, census, census1b, disk or prove (research/runs/M31-llama3-8b.md, "How it was run")
scripts/m33-fix.sh BEFORE AFTER Q241  # milestone M33: GPT-2 124M's request of 16 + 16 tokens with the build before, M33's and the way of 241 queries taking turns, three times each, then Gemma 3 270M's and Llama 3.2 1B's requests, their guests and their tamper cases with M33's build (7,023 s in research/runs/M33-fix.md; BEFORE is commit 61a87bc's build, Q241 this commit's changed by `--q241`: the script's header)
scripts/m38-census.sh TENSOR   # milestone M38: the card's memory by form, counted from the four models' descriptions, and the engine's own count of GPT-2 124M's request of 16 + 16 tokens beside it, every block held and 2 blocks (research/runs/M38-census.md)
scripts/m38-bundle.sh REQUESTS  # milestone M38, second part: what a rented card needs for scripts/m38-gpu.sh, packed into out/m38/m38-bundle.tar (REQUESTS: M35's five request files); sends nothing
scripts/m39-laptop.sh TENSOR   # milestone M39: the witness of Llama 3's form made by the card's table, held to the CPU's on the host's build of the passes, each test file timed, with Llama 3.2 1B's request of 16 + 16 tokens, the engine's own count of its buffers and the census (research/runs/M39-laptop.md); 0 GPU-hours, about an hour and a quarter
scripts/m39-bundle.sh          # milestone M39: what a rented card needs for scripts/m39-gpu.sh, packed into out/m39/m39-bundle.tar with the laptop's integer weights files of GPT-2 124M and Llama 3.2 1B; sends nothing
scripts/m43-bundle.sh M42PROOFS GPT2PROOFS GPT2REQUESTS  # milestone M43: what a rented card needs for scripts/m43-gpu.sh, packed into out/m43/m43-bundle.tar: the code, the programs, the plan's line RUN8B, the SHA-256s of M42's run's five proofs of each model (M42PROOFS and GPT2PROOFS: its m42-proofs.txt and m40-proofs.txt), GPT-2 124M's five requests (GPT2REQUESTS: milestone M35's, request-0.txt to request-4.txt) and the SHA-256s of the two models' files, which the machine downloads itself; sends nothing
scripts/m37-layout.sh BEFORE G1 AFTER  # milestone M37: the request laid out block by block, with RMSNorm's quotient held by form; the three builds' programs and layouts, GPT-2 124M's request of 16 + 16 tokens three times each, the builds taking turns, Gemma 3 270M's and Llama 3.2 1B's requests once each, each guest, and the rotated models' tamper cases with AFTER (research/runs/M37-layout.md; BEFORE is M33's build, G1 the build of commit ba88b62)
scripts/m29-gemma3.sh BEFORE AFTER [full]  # milestone M29: GPT-2 124M's request of 16 + 16 tokens with two builds of `tensor` taking turns, then Gemma 3 270M's R, its request of 16 + 16 tokens, its guest and its tamper cases, and with `full` its full request (about 44 minutes without `full` in research/runs/M29-gemma3.md, once built; BEFORE is commit 72f5df1's build, the script's comments say how; needs out/gemma3-int.bin from scripts/m10-setup.sh)
scripts/verify-release-b.sh    # build B's proof of milestone M34, the asset of the release v0.2.0 ("Verify the published proofs"); run it at the tag. M27's proof, which it named until 13 Dec 2026, verifies at commit a7ec9be with that commit's script
```

`test-all.sh` runs, in 13 steps: the cost-model scripts under `model/`, with the checks that hold the figures of
`README.md`, `INTEGRATION.md` and `ADDING-A-MODEL.md` and those of build B's note to the records and the four
figures of the blog to their script (step 1); the kernel test in `model/kernels` (step 2); `crates/tensor` and `crates/tensor-host` (build B's first slice on synthetic data: a proof accepted, every check
of its verifier made to fire, and its 21 tamper cases refused natively and in its guest; since M17 a block of the
synthetic models equal to `crates/model`'s, its proof accepted natively and in its guest, a changed word at each
place refused, and its 28 tamper cases refused natively and in its guest; since M18 a whole request of the
synthetic models, its witness equal to `crates/model`'s, its proof accepted natively and in its guest with the
claim, `C` and the sizes as its public values, a changed word at each place refused, and its tamper cases
refused natively and in its guest; since M19 at pieces that cut domains across lookup arguments, with 47 tamper
cases, and a proof made with the cells in mapped files equal to one made in memory; since M28 through the operation
library, its statement for GPT-2 124M the one before digest for digest, the public values the claim, `C` and the
description's SHA-256, 50 tamper cases, three of them of the description, and `R` made by streaming equal to `R`
made in memory; since M29 the same of the Gemma-shaped synthetic models through the template of the rotated
decoders, their witness equal to `crates/gemma3`'s stage by stage, with the 55 tamper cases of that template; since
M30 the same of the Llama-shaped synthetic models through that template in Llama 3's form, their witness equal to
`crates/llama3`'s, with its 53 tamper cases, and the proofs made with `R`'s values read from a mapped weights file
equal to those made with `R` laid out; since M33 with every challenge drawn from three words a coordinate and a
proof of work before the lookups' challenges and before each opening's queries, three more tamper cases each, 53,
58 and 56), and
the checks of roadmap item 13's kit (`scripts/m16-local.sh`) and of roadmap items 14 and 15 (`scripts/m20-local.sh`)
(steps 3 and 4); then the tests of the integer GPT-2 that need no download: the NumPy reference and the Rust crates against test
vectors for each primitive and against three small synthetic models, on every logit, the encoding of a
claim and the native reference of a request, the check of the matrix products against vectors made with
Python integers and on the synthetic models, in Rust and a second time in Python, the native side of
the tamper cases with a sweep over every hint of a request on each synthetic model, and a check that
`crates/model`, `crates/gemma3`, `crates/llama3` and `crates/check` have no floating point and that all but
`crates/llama3`, which no guest reads, compile for SP1's guest target; then the
guest in SP1's executor, in mode plain and in mode checked, against the native forward pass on the
synthetic models, with the claims and the hints it must refuse, the tamper cases, each refused for
its reason, a check that the guest program holds no path of the machine it was built on and is the one
the verifier accepts proofs of, and the command that proves, with SP1's mock prover; then the verifier on
files that are no proofs and on forged ones, build B's verifier the same, and the tests of the scripts and of the
model scripts on made-up input (steps 5 to 9); then the exit test of M1 on GPT-2 124M (step 10), and those of M15,
M17 and M19, build B on GPT-2 124M: a slice, a block and the full request, proved on the CPU and verified natively
and in SP1's executor (steps 11 to 13). A passing run ends with `ALL TESTS PASSED`; the exit tests of M1 and M15
alone end with `M1 EXIT TEST PASSED` and `M15 EXIT TEST PASSED`, those of M17 and M19 with their derived figures.

`--quick` needs `scripts/m1-setup.sh --env-only` first; the full run and the exit tests of M1, M15, M17 and M19
need `scripts/m1-setup.sh`. **The full run also needs `scripts/m10-setup.sh`**, which downloads Gemma 3 270M:
whoever runs it is bound by the Gemma Terms of Use ("Set up" above). The two set-ups can be run in either order.
Run the full suite on a committed tree: the exit tests of M15, M17 and M19 record the commit they ran at, and print
whether their files differ from it. The tests that wait for a stand-in on purpose measure time by the clock: a laptop that goes to sleep in
the middle of the suite fails one of them (seen at milestone M11; `research/runs/M11-exit-test.md`, section 5). The M1 exit test compares
the two implementations on the 20 prompts, on greedy replies and on a sequence of 1,024 tokens, makes the
float reference in PyTorch, prints the fidelity report, and measures the first attempt of the milestone
again.

Removed from `main` on 14 Dec 2026, with their steps of the suite (`research/log.md`, 14 Dec 2026): the spikes of
M0 and M14 (`spike/`), the exit tests and runs of the first design's finished milestones, M0, M2 to M5, M7, M9, M10
and M12 to M14, the exit test of M18, which ran at M18's commit only, and `scripts/m5-gpu-verify.sh`, which verified
the GPU proofs of M5, M6 and M8 here and refused changed copies of them. They are at commit `cc8f146`, whose copy of
this section says how to run each and gives the times of the suite with them. Their records stay under
`research/runs/`, and the scripts under `model/` still derive their figures from those records. The two proofs of
`v0.1.0` verify at the tag ("Verify the published proofs").

## Reproduce the numbers

```
python3 -I model/model.py      # operation counts, cycles, per-zkVM multiples (docs/01)
python3 -I model/designs.py    # design 2 to 4 estimates and the GPT-2 sizing (docs/02)
python3 -I model/m0_sp1.py     # per-byte costs, memory rows and projections from the M0 run (docs/05)
python3 -I model/m1_products.py  # products, weights file, largest values of the integer GPT-2 (SPEC-0003)
python3 -I model/m1_runs.py    # percentages, run times and memory from the M1 run (docs/05)
python3 -I model/m2_guest.py   # cycles per multiply-add, where the cycles go, the projection, from the M2 run (docs/01, docs/05)
python3 -I model/m3_checked.py # cycles per multiply-accumulate of the check and per other value, where the cycles go, from the M3 runs (docs/02, docs/05)
python3 -I model/m3_bounds.py  # the bounds of the sums inside the check (SPEC-0002, section 7)
python3 -I model/m4_tamper.py  # the tamper cases of M4: counts, how far the guest ran before it stopped, the sweeps (docs/05)
python3 -I model/m5_proof.py   # the proofs of M5: times, memory, rates; projections from the GPU proofs of GPT-2 (docs/02, docs/05)
python3 -I model/m5_proof.py --m6  # the proof of 512 + 512 tokens of M6 beside what the proofs of M5 project for it (docs/01, docs/02, docs/05)
python3 -I model/m5_proof.py --m8  # the proofs of the program of M7 beside those of M3, the CPU samples, SP1's lines, the throttling (docs/01, docs/02, docs/05)
python3 -I model/serving.py    # the time to serve GPT-2 124M, and proving over serving for each proof (docs/01, docs/02, docs/05)
python3 -I model/serving.py --proofs research/runs/M8-exit-test.md  # the same for the proofs of M8 (docs/01, docs/02, docs/05)
python3 -I model/serving.py --design1  # design 1 on the full request at the rates of the proofs of M6 and M8, projected (docs/02)
python3 -I model/guest_loops.py  # the inner loops of the guest, read from its disassembly; needs the guest built
python3 -I model/m7_guest.py   # cycles and prover gas of every step of milestone M7 (RESULTS.md)
python3 -I model/m5_proof.py --m9   # the proofs of milestone M9, configuration by configuration (RESULTS.md)
python3 -I model/serving.py --proofs research/runs/M9-exit-test.md  # their multiples of serving cost
python3 -I model/m10_gemma3.py # the integer Gemma 3: products, hints, weights file, bounds; --runs, --tamper for its recorded runs
python3 -I model/m5_proof.py --m10  # the proofs of Gemma 3 270M beside GPT-2's (RESULTS.md)
python3 -I model/serving.py --m10   # the time to serve Gemma 3 270M and its multiples beside GPT-2's
python3 -I model/m10_touched.py     # what the second architecture touched, from git diff --numstat
python3 -I model/m12_stage2.py      # milestone M12: one request against a batch, the part paid once per proof, where the cycles go (RESULTS.md)
python3 -I model/m12_stage2.py --touched  # what milestone M12 touched, by area, from git diff --numstat
python3 -I model/m12_stage2.py --proofs   # the proofs of milestone M12 on its one machine: the control, the two GPU servers, a batch of eight, the full requests
python3 -I model/m13_precompile.py  # milestone M13: SP1's 256-bit multiply-add in place of the check's sums, and the projection for a dedicated table (RESULTS.md)
python3 -I model/m14_verifier.py   # milestone M14: the unit costs of a proof verifier in SP1's guest, and the gas of verifying a full request of each model (RESULTS.md, docs/02)
python3 -I model/m15_slice.py      # milestone M15, build B's first slice, from its record: the CPU prover, the guest by stage, its units against M14's, the prover's counts (RESULTS.md, docs/07); with research/runs/M15-q34-rerun.md as argument, the same after Q34, and with research/runs/M15-review-rerun.md the third run, with research/runs/M15-q35-rerun.md the fourth, after Q35
python3 -I model/m17_block.py      # milestone M17, one block of GPT-2 124M with build B, from its record: the CPU prover's time and memory, the guest by stage, the zero-checks' gas beside section 4's price, the tamper cases (RESULTS.md, research/runs/M17-block.md)
python3 -I model/m18_model.py      # milestone M18, a whole request of GPT-2 124M with build B, from its record: the model laid out at each number of positions, the CPU prover's time beside the control and its memory, the guest by stage with its public values, the tamper cases (RESULTS.md, research/runs/M18-model.md)
python3 -I model/m24_guest.py      # roadmap item 18, milestone M24: the whole request's verifier in SP1's guest since it was made lighter, its gas by stage beside M19's guest on the same proofs, SP1's step on the cards, the trials (research/runs/M24-guest.md, the exit test's record since M24; python3 -I model/m19_full.py research/runs/M24-guest.md reads it as M19's)
python3 -I model/m19_full.py       # milestone M19, GPT-2 124M's full request with build B, from its record: the model laid out, the CPU prover's time by phase beside the control and the plan's projection, its memory and the swap-outs, the guest by stage beside its projection, the tamper cases (RESULTS.md, research/runs/M19-full.md)
python3 -I model/stage4_b.py       # roadmap item 9, build B (stage 3 since 14 Dec 2026): the field, the cells, the commitment, the verifier's gas, a projected time on each card, the first slice (docs/07); --check holds that note to it, and its deciding figures in four more documents to the sentences the script writes
python3 -I model/m16_cards.py      # roadmap item 13, milestone M16: the projected time of a full request on each card from the bench's times, and the rental's GPU-hours (research/runs/M16-cards.md)
python3 -I model/item14_plan.py --check  # roadmap items 14 and 15, the plan: memory, the piece on each machine, the laptop's gas and time, the GPU-hours expected; held to section 12 of docs/07
python3 -I model/m20_card.py      # roadmap items 14 and 15, milestones M20 and M21: the full request on one card, from the results of its run, beside serving and the control; the GPU-hours against the cap (research/runs/M20-card.md; --next H estimates the next rental)
python3 -I model/m22_card.py      # roadmap item 16, milestone M22: each phase of the full request on one L40S split into the card's work, the moving and the host's work; the GPU-hours of items 16 to 19 against the cap (research/runs/M22-card.md; --next H estimates the next rental)
python3 -I model/m23_card.py      # roadmap item 17, milestone M23: the exit test with the lookups' inputs read on the card, beside M20's with the controls, and part by part beside M20's way on the same machine (research/runs/M23-card.md, from the run of M22-card.md)
python3 -I model/m25_h200.py      # roadmap item 19, milestone M25: the full request proved and GPT-2 124M served on one H200, the multiple from the two measured halves, beside the benchmark's asserted serving time and M21's run; the GPU-hours of items 16 to 19 (research/runs/M25-card.md)
python3 -I model/m26_card.py      # roadmap item 20, milestone M26: the full request with the trees many states of SP1's permutation to a call and the witness's products by crates/model's rows, on one L40S and one H200, beside the exit test before it; the GPU-hours of item 20 against its ceiling
python3 -I model/m27_card.py      # roadmap item 20, milestone M27: the full request with the witness's cells copied a run at a time and its memory asked for as zeros, on one L40S and one H200, beside M26's exit test on a card of the same kind
python3 -I model/m28_general.py   # milestone M28: GPT-2 124M through the operation library and its description against the build before, the stop rule of 5 %; R by streaming at larger sizes (research/runs/M28-compare.md)
python3 -I model/m29_gemma3.py    # milestone M29: Gemma 3 270M through the template of the rotated decoders, R, its request of 16 + 16 tokens, its guest's gas and its tamper cases; GPT-2 124M against M28's program (research/runs/M29-gemma3.md; --derive: the full request's peak memory, derived)
python3 -I model/m30_llama3.py    # milestone M30: Llama 3.2 1B through the rotated template in Llama 3's form, R, its request of 16 + 16 tokens with R's values from the mapped weights file, its guest's gas and its tamper cases; Gemma 3 270M's request with R's values from the file and laid out; GPT-2 124M against M28's program (research/runs/M30-llama3.md; --derive LOG, the requests' peak memory derived)
python3 -I model/m31_llama3_8b.py  # milestone M31: Llama 3.1 8B on a rented CPU machine: its weights file, its fidelity beside Llama 3.2 1B's and crates/llama3's replies, R, its request of 16 + 16 tokens, its guest's gas and its tamper cases; the census of its full request against the benchmark's machine: the card by phase, the host, the disk, what the peak holds (research/runs/M31-llama3-8b.md)
python3 -I model/m32_plan.py      # milestone M32, before its run: each model's full request in the card's memory (the census, derived) against an H200, and the run's GPU-hours (projected) (research/runs/M32-h200.md)
python3 -I model/m32_plan.py --again  # the GPU-hours of M32's run on one H200 again with M33's program, model by model, projected from M32's own steps without M27's build, GPT-2 124M's try in 32-bit floats assumed (research/runs/M32-h200.md)
python3 -I model/m32_h200.py      # milestone M32: GPT-2 124M, Gemma 3 270M and Llama 3.2 1B proved on one H200 and served there, the multiples over serving on the same machine; GPT-2 124M by M27's build on the same machine; the GPU-hours (research/runs/M32-h200.md)
python3 -I model/m33_fix.py       # milestone M33: every challenge from three words a coordinate, and proofs of work of 16 bits; GPT-2 124M against the build before and the way of 241 queries, the stop rule of 5 %; Gemma 3 270M's and Llama 3.2 1B's requests, their guests' gas and their tamper cases (research/runs/M33-fix.md)
python3 -I model/m38_census.py    # milestone M38: the census of the card's memory by form held to the engine's own count, every block held and 2 blocks, and the four models' requests of 512 + 512 tokens against the card's memory, with the process's own and SP1's server from M32's and M36's records (research/runs/M38-census.md)
python3 -I model/m38_plan.py      # milestone M38, second part, before its rental: the GPU-hours of scripts/m38-gpu.sh on one H200, projected from M36's, M34's, M32's and M37's records
python3 -I model/m38_h200.py      # milestone M38 on two H200s: the card's check, GPT-2 124M's request of 16 + 16 tokens and three sessions of 512 + 512 tokens with M36's switches, every block held and 2 blocks; the engine's peaks beside the census, SP1's server's own memory, the makings, the GPU-hours (research/runs/M38-h200.md)
python3 -I model/m39_int8.py      # milestone M39: the card's int8 products of Llama 3's form, every sum of a pair of pieces and every whole sum against 2^31, at Llama 3.2 1B's and Llama 3.1 8B's sizes and the largest the statement takes (derived)
python3 -I model/m39_census.py    # milestone M39: the census of Llama 3's form with the card's witness held to the engine's own count on Llama 3.2 1B's request of 16 + 16 tokens, then Llama 3.2 1B's and Llama 3.1 8B's requests of 512 + 512 tokens beside an H200's memory (research/runs/M39-laptop.md)
python3 -I model/m39_plan.py      # milestone M39, before its rental: the GPU-hours of scripts/m39-gpu.sh on one H200, projected from M36's, M32's and M30's records and the laptop's run (research/runs/M39-laptop.md)
python3 -I model/m43_plan.py      # milestone M43, before its rental: R's copy once a session and SP1 beside the next tensor proof, projected for Llama 3.1 8B and GPT-2 124M on one H200 from M42's run; SP1's cycles by stage (research/runs/M43-h200.md)
python3 -I model/m43_h200.py      # milestone M43's run on one H200, 20 Dec 2026: what R's copy once a session and SP1 beside the next tensor proof gave GPT-2 124M's and Llama 3.1 8B's sessions, the proofs against M42's run's, the card's use and memory, the rental (research/runs/M43-h200.md)
python3 -I model/m44_instruct.py  # milestone M44, 21 Dec 2026: Llama 3.1 8B Instruct's file, its R on the laptop with GPT-2 124M's and Llama 3.2 1B's as controls, R's time on the benchmark's machine, projected
python3 -I model/m44_bound.py --check  # milestone M44: D-026's terms for Llama 3.1 8B and its Instruct model and the program recorded since M37, from the record's census; SECURITY.md holds its sentence
python3 -I model/m37_layout.py    # milestone M37: the request's columns laid out block by block, and RMSNorm's quotient held by form; the layouts against M33's, the census's n and height at every number of exceptions, the three builds' proofs and guests' gas on GPT-2 124M's, Gemma 3 270M's and Llama 3.2 1B's requests of 16 + 16 tokens, the layout's change beside its projection, the tamper cases (research/runs/M37-layout.md)
python3 -I model/soundness_b.py --check  # build B's soundness terms on each model's full request and the largest under each way of mending them; the note holds this output (research/soundness-terms-build-b.md)
python3 -I model/soundness_bound_b.py --check  # a draft for the maintainer's decision (P-12): the conjectured bound of M33's program from those terms; the draft holds this output (research/soundness-bound-build-b.md)
python3 -I model/adapter_rehearsal.py  # the benchmark adapter's rehearsal on one H200: GPU-hours of the prove and of item 6's starts (research/runs/adapter-rehearsal.md)
python3 -I model/rtx_pro_6000.py   # GPT-2 124M on one RTX PRO 6000 beside machine 3 of M12: the control, its GPU permits, the gate (research/runs/rtx-pro-6000-gpt2.md)
python3 -I model/fidelity_gate.py --check  # roadmap item 4: the benchmark's fidelity check and its petal on GPT-2 124M's replies, from the matched prefixes of research/runs/fidelity-gate.md; --check sets each figure beside the benchmark's
python3 -I model/public.py --check  # the figures of README.md and INTEGRATION.md, and those moved out of README.md on 14 Dec 2026, each from a record, and that they stand there
python3 -I model/figures.py --check # the four figures of the blog (docs/figures/) are what the script draws from those figures
```

`fidelity_gate.py` reads the matched prefixes of `research/runs/fidelity-gate.md`, which
`scripts/fidelity-gate.py` measures: the integer GPT-2's greedy replies to the inference-proofs benchmark's 15
prompts of its GPT-2 rung, made on this machine, scored against the benchmark's reference replies beside its
controls and the claimed outputs of its three sessions. To measure them yourself: `scripts/m1-setup.sh`,
`cargo build --release`, then `python3 -I scripts/fidelity-gate.py --prompts FILE --fetch`, where FILE is the
benchmark's prompt file, made in a checkout of the benchmark at commit `bf33f043` by its own command
`iproofs level prompts gpt-2 --out DIR`; the script downloads the benchmark's other files into `attachments/raw/`
and stops if any file, the prompts' included, is not the one of the record. No GPU; about a minute on the laptop.

`m1_runs.py` takes its inputs from the recorded run, `research/runs/M1-exit-test.md`; the M1 exit test also
calls it on its own output, so a run of `scripts/m1-exit-test.sh` ends with the figures derived from that
run. To measure the fidelity yourself: `scripts/m1-setup.sh`, then `scripts/m1-exit-test.sh`.

The exit tests and runs of the first design's finished milestones that the paragraphs below name were removed from
`main` on 14 Dec 2026 and are at commit `cc8f146` (`research/log.md`, 14 Dec 2026); the scripts under `model/`
stay, and derive the figures from the tracked records.

`m2_guest.py` works the same way with `research/runs/M2-exit-test.md` and `scripts/m2-exit-test.sh`. Its
counts of multiply-adds and of nonlinear values come from `model/designs.py`, and
`python3 -I model/m2_guest.py --estimate 16 16` prints the estimate that was made before the guest was
first run on GPT-2. To measure the cycles yourself: at commit `cc8f146`, `scripts/m1-setup.sh`, then `scripts/m2-exit-test.sh`.

`m3_checked.py` works the same way with `research/runs/M3-exit-test.md` and `scripts/m3-exit-test.sh`, and
`python3 -I model/m3_checked.py --project` prints the request of 512 + 512 tokens as projected from the
run of 16 + 16. `designs.py` no longer holds guesses for the cost of the check, of the hints and of the
other values of GPT-2: it reads the measured rates from the same recorded run, through `m3_checked.py`,
and `python3 -I model/designs.py FILE` takes them from another run instead. To measure them yourself, at commit `cc8f146`, 
`scripts/m1-setup.sh`, then `scripts/m3-exit-test.sh`, and `scripts/m3-extra-runs.sh` for the full
request.

Cycle counts and prover gas are figures of one guest program, and the prover gas depends on the
addresses its code lies at. Both scripts print a `PROGRAM` line (`crates/sp1/target/release/intgpt2-sp1
program` prints it on its own): the size and the SHA-256 of the file of the guest that was built. If
the line is the one of the record, 204,360 bytes and `8b2b9942...bf06`, in full in
`research/runs/M3-exit-test.md`, section 2, the checkout runs the recorded program. The line was the
same in the three folders of the record, whose paths have different lengths, and so were the cycles
and the gas (measured). No other machine was tried (`crates/README.md`, "The guest program and the
folder of the checkout").

`m4_tamper.py` works the same way with `research/runs/M4-exit-test.md` and `scripts/m4-exit-test.sh`,
and `python3 -I model/m4_tamper.py --control` compares the control of the tamper cases with the run of
milestone M3 on the same request. To run the tamper cases yourself: at commit `cc8f146`, `scripts/m1-setup.sh`, then
`scripts/m4-exit-test.sh`; on `main` too, `intgpt2-sp1 tamper --only NAME` runs single cases (`crates/README.md`,
"Tamper tests").

`m5_proof.py` works the same way with `research/runs/M5-exit-test.md` and `scripts/m5-exit-test.sh`, and
reads the log of `scripts/m5-gpu-run.sh` and its tables of samples as well. From the CPU proofs of a
synthetic model it projects nothing; from each request of GPT-2 124M proved on the GPU in part B it projects
the larger ones of 64 + 64 and 512 + 512 tokens. With `--m6` it reads `research/runs/M6-exit-test.md` instead,
with the proofs of GPT-2 124M of part B of M5 as the starting points of the projections, and puts the measured
proof of 512 + 512 tokens beside them; `--bases FILE` does the same with any file. Without either option it
prints what the record of M5 quotes. To make the CPU proofs yourself: at commit `cc8f146`, `scripts/m1-setup.sh`, then
`scripts/m5-exit-test.sh`. The GPU proofs need a machine as in "Set up, M5".

`serving.py` reads the recorded serving run, `research/runs/serving-time.md`, and the proving times from the
records of M5 and M6; it takes the log of a run of your own as its argument. To serve GPT-2 124M yourself you
need a Linux machine with an NVIDIA GPU: copy `scripts/serve-gpt2.py` and `scripts/serve-gpt2-gpu.sh` there and
run the second (it says what it needs).

`m0_sp1.py` takes its measured inputs from the recorded run, `research/runs/M0-exit-test.md`. To derive the
same figures from a run of your own, at commit `cc8f146`, `scripts/m0-exit-test.sh > my-run.txt`, then
`python3 -I model/m0_sp1.py my-run.txt`. `scripts/m0-extra-runs.sh` makes the repeated and larger runs of
section 7 of that file; append its output to `my-run.txt` to get the ranges over them as well.

The instruction counts come from compiled RISC-V loops in `model/kernels/`. To rebuild the assembly (Rust
with the `rust-src` component):

```
cd model/kernels
RUSTC_BOOTSTRAP=1 cargo rustc --lib --release --target riscv64imac-unknown-none-elf -Zbuild-std=core -- --emit asm
cargo test --release           # checks the packed kernel against the plain loop on the host
```

