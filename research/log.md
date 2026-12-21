# Research log

What was done and found, newest last. Figures carry the grades defined in the README.

## 20 Nov 2026: baseline, designs, prior art

### Method

- Yardstick read from the benchmark's own page (`docs/00-question.md`).
- Operation counts derived from the published model shape; checked against the published parameter count.
- Instructions per multiply-accumulate counted in real compiler output for three ways of writing the inner
  loop (`model/kernels/`). A first version of the packed kernel was wrong: it added 16 products before
  extracting, but the next coefficient lands on bit 63, so the field is 21 bits and at most 10 products fit.
  Fixed to 8 with a mask and tested against the plain loop.
- Per-zkVM facts collected from each project's repository and documents at a pinned commit, by automated
  readers, into `research/evidence/`. The figures the result depends on were then re-checked by hand
  (`docs/06-sources.md`). Three evidence files are partial; Airbender's facts were extracted by hand
  (`research/evidence/airbender-notes.md`).
- Throughput cross-checked against two independent sources: ethproofs (self-reported by prover teams) and the
  Ethereum Foundation's zkEVM benchmark runs (measured by a third party). Both were recomputed from the raw
  data with the scripts in `research/evidence/scripts/`.
- No zkVM was run and no GPU was used.

### Findings

1. One Llama 3.1 8B layer at 1,024 tokens is 2.276 x 10^11 multiply-accumulates; the request is
   7.553 x 10^12 (derived).
2. A RISC-V loop takes 7.0, 4.875 or 1.625 instructions per multiply-accumulate (plain, unrolled, packed on
   64-bit); measured as a static count.
3. Design 1 costs 2 x 10^7 to 10^9 times serving on published rates (derived). The published RISC Zero
   datasheet PDF dates from April 2023 and was not used.
4. The "million-fold" figure in circulation compares proving with native execution of the same program.
   Executing the scalar guest is already about 2.3 x 10^5 times serving; proving is about 200 times
   executing (derived from one vendor's two figures).
5. In SP1, 59 % of the trace cells of the matmul loop are register and memory access, 23 % are a wide
   multiplier proving a narrow product (derived from the column structs).
6. Three of the six zkVMs bound one execution below the size of one layer: ZisK at 2^36 steps, Airbender at
   2^30 cycles, Jolt at 2^31 rows. Only SP1 and Jolt can address the whole 8 GB model.
7. Airbender's repository now has one circuit per opcode family; its column counts are in the notes file.
   Which code produces its self-reported leaderboard rate was not established.
8. At a target of 10,000 the prover may spend 57 ps per multiply-accumulate; one committed element costs
   134.7 ps in a measured GPU prover. Design 1 cannot reach the target at any VM speed (derived).
9. Checking matmuls by random projection in the guest (design 2) is estimated at about 10^5, with no prover
   change; an inner-product precompile (design 3) at 2 x 10^4 to 1.5 x 10^5; tensor precompiles (design 4) in
   the 10^3 to 10^4 class. All three are rough estimates resting on unmeasured assumptions
   (`docs/02-designs.md`).
10. The ideas are published: the glue-and-coprocessor pattern (2024), a zkVM-with-precompiles blueprint for
    training verification (June 2026), a tensor-instruction system built on Jolt (February 2026), and the
    random-projection check inside EZKL and the SASH prover. No built and measured implementation of design 2
    or 3 on a general-purpose GPU zkVM was found (`docs/03-prior-art.md`).
11. For GPT-2 124M, design 2 is estimated at 6 to 55 GPU-minutes per reply depending on the zkVM. (A
    figure in dollars at a rental index stood here until 27 Nov 2026: `plan/DECISIONS.md`, D-014.) Compute is
    not the obstacle; engineering is.

### Contradictions between sources, left open

- Airbender: 249 s per block in an Ethereum Foundation run of v0.1.0 on an 8 x RTX 5090 host (Dec 2025)
  against 6 s self-reported on one RTX 5090 (Nov 2026). Different versions; not reconciled.
- ZisK: 16 s per block in an Ethereum Foundation run of v0.16.1 on 8 x RTX 5090 (Mar 2026) against 3.2 s
  self-reported on 4 x RTX 5090 (Nov 2026), and 481M against 62M cycles per block. Different versions and
  guest programs.
- OpenVM: 19.4 M instructions per second in a vendor post (RTX 5090, 2.0 beta) against 4.7 to 7.2 M in the
  project's CI (RTX PRO 4500, v2.1.0). Different GPU, version and workload.
- RISC Zero's optimisation guide gives cycle counts that match no constant in the current circuit; the code
  was taken as authoritative.

## 21 Nov 2026: decision, and the repository split into research and planning

- Decided: the first build is design 2 on GPT-2 124M; SP1 is the proposed zkVM, unconfirmed until its GPU
  prover licence is read (`plan/DECISIONS.md`, D-006; reasons for SP1 in `docs/04-zkvm-choice.md`).
- `docs/` now holds research only, with `docs/README.md` as the map and `docs/FAQ.md` for the questions
  already asked. `plan/` holds planning: architecture, build plan and the earlier candidate directions.
- Added to `docs/02-designs.md`: why every design proves an integer model, what changes between design 2 and
  design 3, and how the estimates sit against the two measured figures on the benchmark.
- New estimate recorded in `model/designs.py` and `docs/02-designs.md`: two anchors for design 4's nonlinear
  values, 1.5 x 10^2 and 6 x 10^3, depending on whether tensors pass through the zkVM's memory.
- Added `docs/explainer.html`, a self-contained page with an analogy and a small interactive demo per design.
- Nothing was built or measured on this day.
- Review of `plan/` on the same day. Verified: GPT-2 is under OpenAI's "Modified MIT License". Derived: the
  hints are 1.96 x 10^8 values (0.78 GB) for GPT-2 and 2.15 x 10^9 (8.6 GB) for Llama 3.1 8B, so the flat
  guess for their cost is probably 2 to 3 times low (Q3). Marked as unsettled in `plan/ARCHITECTURE.md`: the
  field parameters of the check, and SP1 on the development machine.

## 21 Nov 2026: milestone M0, toolchain spike on SP1 6.10.0

**The exit test passed and the stop rule did not fire.** SP1 installs and runs on the development machine,
a trivial guest executes with a cycle count, the licence of SP1's GPU prover was read and allows this use,
and hint passing and reading 100 MB of input work. Transcript with every command:
`research/runs/M0-exit-test.md`. Nothing was proved and no GPU was used; these are measurements of this
project's spike programs in SP1's local executor, not a benchmark of SP1.

### Method

- SP1's licence files, installer scripts and the source of everything the spike uses were read at release
  tag `v6.10.0`, commit `d83ed91`, in a shallow clone under the ignored `attachments/raw/` that was never
  built or run (`research/evidence/sp1-findings.md`, section H). Where a documentation page and the source
  disagreed, the source was followed and the difference noted.
- Spike code in `spike/m0/`: three guests (read, sum and hash an input; check a hint; one field loop), a host
  command and tests. The field arithmetic was tested first, against 128-bit remainders. Every value a guest
  commits is compared with a native computation (the host uses the unpatched `sha2` crate).
- Machine: Apple M4 Pro, 14 cores, 24 GB, arm64 macOS (printed by the exit test); SP1 uses its portable
  executor there. Derived and projected figures: `python3 -I model/m0_sp1.py`, which reads its measured inputs
  from the transcript.

### Findings

1. **Licence (Q18 for SP1, settled).** SP1 and its GPU prover are "MIT OR Apache-2.0": root licence files,
   workspace manifest, all 19 GPU prover crates, and the prebuilt `sp1-gpu-server` binary, which the SDK
   downloads from the release page and which carries no other terms. Research use is allowed; no clause
   concerns benchmarks or publishing results, nor do NVIDIA's CUDA and driver licences. A reading of the texts,
   not legal advice. (Corrected the same day: section 2.8 of NVIDIA's driver licence was missed; entry below.)
2. **Install.** `sp1up --version v6.10.0` puts 1.3 GB under `~/.sp1` without `sudo` (measured):
   `cargo-prove` 49 MB, a Rust toolchain with the RISC-V target 1.0 GB, and a 313 MB archive it leaves
   behind. `cargo prove --version` prints `cargo-prove sp1 (d83ed91 2026-10-23T15:22:23.918277000Z)`.
   Building SP1's crates also needs `protoc`; `scripts/install-protoc.sh` puts version 29.4 (8 MB) in the
   checkout. Docker was not needed.
3. **Trivial guest.** A guest that starts and stops: 1,112 cycles, 3,191 units of prover gas (measured).
4. **Reading 100 MB.** 96 cycles, at any size (derived: the read-only run, 1,208 cycles, minus the
   start-up run, 1,112; both measured): a buffer arrives through two syscalls and no instruction copies
   it. An 800 MB buffer was read in the same 1,208 cycles (measured).
5. **Summing and hashing 100 MB.** Sum: 400,001,273 cycles, 4.000 per byte. SHA-256 through SP1's
   precompiles: 340,627,428 cycles, 3.406 per byte, 218.0 per 64-byte block. Both together: 740,627,505
   cycles and 1,691,151,270 PGU in 7.27 s (measured; the per-byte and per-block figures derived). The sum
   and the digest equalled the native values.
6. **Cycles understate hashing in SP1.** The hash run costs 12.685 PGU per byte, 3.72 PGU per cycle, against
   1.07 for the sum loop. A SHA-256 block is 811.9 PGU (all derived).
7. **SP1's gas report leaves out memory initialise and finalise rows**, as the reading of 20 Nov suspected.
   The function that would count them has no caller at `d83ed91`, and a guest that only reads 100 MB reports
   3,267 PGU. The rows are 542 trace cells per 8-byte word: 6.775 x 10^9 cells for 100 MB, 16.8 full
   shards, 1.387 x 10^8 PGU by SP1's formula (derived). That is 8 % on top of the hash-and-sum run and 32 %
   on top of the sum run.
8. **Hints.** They travel on SP1's input stream (`SP1Stdin::write` on the host, `sp1_zkvm::io::read` in the
   guest); SP1's source calls that stream prover-controlled. The example guest checks a hinted quotient with
   one multiplication: the honest hint is accepted (1,522 cycles) and a wrong one ends the run with exit
   code 1 (measured). Other mechanisms in 6.10.0, not used: unconstrained blocks with `io::hint`, hooks on a
   file descriptor, proofs as input.
9. **Field spike (Q2).** Cycles per multiply-accumulate in the field 2^61 - 1, one million products, as a
   difference of two runs (measured): field x field 22.00 reduced every step and 8.59 with a `u128`
   accumulator reduced every 32 products; int8 x field 24.00 and 11.00; int32 x field 24.00 and 11.00;
   int8 x two field elements in one pass, which is the planned two-challenge check, 19.00. All results
   equalled the native ones. The assumption in `model/designs.py` is 15 per multiply-accumulate of the
   check; it was left unchanged, because this is a spike on toy loops and M3 measures the real one. If 19
   held, the GPT-2 design 2 estimate would be 1.47 x 10^10 to 2.79 x 10^10 cycles instead of 1.28 x 10^10
   to 2.60 x 10^10 (projected).
10. **What the run says for Q3.** Reading hints costs no cycles; hashing them does. At the derived rate of
    3.406 cycles per byte the 0.78 GB of GPT-2 hints is 2.67 x 10^9 cycles, against the 10^9 assumed, and
    9.9 x 10^9 PGU, plus 1.1 x 10^9 PGU-equivalent of unreported memory rows (projected). In cycles that
    would raise the GPT-2 design 2 estimate by 6 to 13 % (projected). If every other cycle of design 2 cost
    1 PGU, which is an assumption, binding the hints with SHA-256 would be 29 to 45 % of the total in gas
    terms, against 4 to 8 % in the cycle estimate. Whether gas predicts GPU time for this workload is Q4.
11. **Executor throughput**, for planning runs against the two-hour limit (one run each). With gas
    estimation on, which is the only mode that reports cycle counts: 7.4 x 10^7 cycles per second on the sum
    loop, 6.1 x 10^7 on the hash and 1.0 x 10^8 on both together (measured). With it off: 2.4 x 10^8,
    8.8 x 10^7 and 1.3 x 10^8 (derived: the cycle count of the run with gas estimation over the wall time
    of the run without). Over the recorded runs of a case, nine for most, the slowest was 0.4 to 3.9 %
    above the fastest, and 16.0 % for the hash-and-sum case with gas estimation (derived). At 6.1 x 10^7 a
    two-hour run is 4.4 x 10^11 cycles (derived). The design 2 estimate for a full request is 3 to 7
    minutes; the design 1 estimate, 5.67 x 10^11 cycles, is 155 minutes and must not be run in full
    (projected).
12. **Executor memory.** Peak footprint with gas estimation on: 0.54 GB to read 100 MB, 2.04 GB to sum it,
    5.38 GB to hash it, 8.19 GB for both in the run of the exit test and 8.10 to 9.24 GB over the nine
    recorded runs of that case; 8.45 GB to sum 400 MB; 4.85 GB to read 800 MB. With gas estimation off,
    0.65 to 0.66 GB resident for 100 MB in every mode (measured). The growth is the trace buffered for the
    gas estimator; with a single gas worker the peak was 6.89 to 6.90 GB in three runs (measured), which
    suggests a ceiling on long runs, but no long run was made.

### Differences between SP1's documentation and its source at 6.10.0

- The page on advanced proving describes a bump allocator as the default and a 1 GB input limit with the
  embedded allocator. In the source the embedded allocator is the default and the input region is 2^34
  bytes. The spike read 800 MB.
- The page on prover gas describes a regression over shard shapes from SP1 V4. The code computes
  (3 x trace area + constraint count) / 191, as the reading of 20 Nov found.
- The code samples on the documentation pages call `client.execute(ELF, &stdin).run()`. In 6.10.0 the call
  is `client.execute(elf, stdin).await`.

### Changed in the repository

New: `spike/m0/`, `scripts/` (`test-all.sh`, `m0-exit-test.sh`, `install-protoc.sh`, `env.sh`),
`model/m0_sp1.py`, `research/runs/M0-exit-test.md`. Decision D-007: SP1 is the first zkVM (P-4 settled); new
pending decision P-8: how hints and weights are bound. The documents were brought up to date. `model/designs.py`
and `model/model.py` are unchanged, and so is every figure they print.

### Not done, and limits

- No proof was generated: SP1's prover needs an NVIDIA GPU on x86-64 Linux (milestone M5). Tested on arm64 macOS
  only.
- Timing and memory are from one laptop, one run each, except the 100 MB cases that sum or hash (nine runs each).
- The field loops are plain Rust and not tuned; the 32-bit side of Q2 was not measured. Only SHA-256 was measured
  as a hash.
- The crates published on crates.io at 6.10.0 were not diffed against the tag that was read.
- The licences of the other five GPU provers, and the terms of a GPU rental, were not read. Whether NVIDIA's
  driver licence allows the rented GeForce cards that the estimates assume is open (entry below).

## 21 Nov 2026: the M0 record corrected after an audit

An audit of the M0 branch found figures with no recorded source, and derived figures graded as measured. The
result of the exit test did not change.

- **Recorded again** in fresh clones: the test suite four times (first run, once built, `--quick`, and a first
  run in a second clone), the exit test on its own, and a new script, `scripts/m0-extra-runs.sh`, which runs
  each 100 MB case five more times, runs the largest case with one gas worker and tries larger inputs. Every
  cycle count and PGU figure is the same as in the first recording; the figures that rest on wall times and
  memory moved:

  | Figure | First recording | Now |
  |---|---|---|
  | executor speed with gas estimation, cycles per second | 5.9 x 10^7 to 9.6 x 10^7 | 6.1 x 10^7 to 1.0 x 10^8 |
  | executor speed without it (derived), cycles per second | 8.5 x 10^7 to 2.3 x 10^8 | 8.8 x 10^7 to 2.4 x 10^8 |
  | cycles in a two-hour run at the slowest rate (derived) | 4.2 x 10^11 | 4.4 x 10^11 |
  | design 2, full GPT-2 request, in the executor (projected) | 4 to 7 minutes | 3 to 7 minutes |
  | design 1, full GPT-2 request, in the executor (projected) | 161 minutes | 155 minutes |
- **Three figures replaced by recorded ranges.** The first text gave a peak footprint of up to 9.5 GB, a wall
  time of up to 8.7 s for the largest case, and about 10 % between repeated runs, from runs whose output was not
  kept. The nine runs of that case in the transcript give 8.10 to 9.24 GB and 7.274 to 8.439 s, the slowest
  16.0 % above the fastest; for the other cases the slowest is 0.4 to 3.9 % above the fastest. The high figures
  belong to the exit test inside the test suite (7.511 to 8.439 s with 8.27 to 9.24 GB, the largest directly
  after a build), against 7.306 to 7.397 s with 8.10 to 8.21 GB in the five repeats of `scripts/m0-extra-runs.sh`.
  Why was not examined.
- **Grades corrected.** The 96 cycles and 76 PGU of reading (a difference between two runs), the per-byte and
  per-block rates, and the executor rate with gas estimation off are derived. The rule is written at the top of
  the transcript and of `model/m0_sp1.py`: measured is what a command printed about its own run; derived is what
  `model/m0_sp1.py` computes from that.
- **Arithmetic moved into the script.** `model/m0_sp1.py` now prints: the effect of the derived hint-hashing rate
  on the GPT-2 design 2 estimate (+13 % at 10 instructions per other value, +6 % at 40); the PGU per cycle of the
  loops (0.87 to 1.07, which the text had rounded to "0.9 to 1.1"); 2 x 24.00 = 48.00 cycles for a pair of
  products reduced at every step; the loop's own `addi` and `bne`; the share of first-touch memory rows in the PGU
  of each field loop (34 to 72 %, which the text had called "about half"); and the wall time and peak memory of
  every recorded run. Corrected: `plan/ARCHITECTURE.md` said the rate from M0 would add "about 15 %" to the
  design 2 figures; that belonged to the earlier guess of 2.9 x 10^9 cycles, and for 2.67 x 10^9 it is 6 to 13 %.
- **Sizes, times and the machine now have commands.** The exit test prints the processor, the cores and the
  memory; both test scripts print their own wall time. The transcript records the installed sizes in bytes and
  the download sizes, the first run in a fresh clone (89 s and 104 s in two clones, of which Cargo reports
  49.91 s and 1m 02s for compiling the spike with the SP1 SDK, crates already downloaded), the build output
  (1.6 GB as `du` prints it), a run once built (37 s) and a `--quick` run (2 s), and the largest process of each
  (7.49 GB, 8.33 GB and 0.82 GB resident). The first text's "a few minutes" for the first build and "under 1 GB"
  for `--quick` had no recorded run behind them.
- `model/designs.py` and `model/model.py` are unchanged, and so is every estimate they print.

## 21 Nov 2026: the licence section of the M0 transcript made repeatable

A second check of the M0 branch, from clean checkouts by the written commands only, could not run four commands
in section 1 of `research/runs/M0-exit-test.md`: they read the release archive of SP1's GPU server and three
licence pages under the ignored `attachments/raw/m0-licence/`, and no command made those files. No figure and no
finding changed.

- **Section 1 recorded again**, in a fresh clone at commit `f5943a8`, as one block that starts from an empty
  `attachments/`: the line of SP1's source that builds the download address
  (`crates/cuda/src/server.rs:106 @d83ed91`), the `curl` lines for the archive and the three pages, and
  `research/evidence/scripts/htmltext.py`, which turns each page into text.
- **Same values as the first recording**: the archive is 141,003,249 bytes with SHA-256 `20ee4b96...1bdb` and
  lists one file, `sp1-gpu-server`, of 263,979,648 bytes; the word "benchmark" occurs in none of the three texts
  (measured). The pages fetched were byte for byte the copies kept from the first recording.
- **One command changed.** The `grep -c` line now ends in `| sort`: on the development machine the interactive
  shell runs ugrep under the name `grep`, which prints the three lines in an order that changes from run to run.

## 21 Nov 2026: a limit in NVIDIA's driver licence that the M0 reading missed

A third check of the M0 branch found that the reading of NVIDIA's driver licence left out a section that bears on
the plan. The exit test of M0 is not affected: SP1's own licence is as summarised, and no GPU was used. What is
affected is the choice of GPU to rent at milestone M5.

- **What was missed.** The M0 reading looked for what NVIDIA's two licences grant and for the word "benchmark".
  Section 2.8 of the driver licence (https://www.nvidia.com/en-us/drivers/nvidia-license/, text marked
  "v. February 25, 2025", fetched 21 Nov 2026) says: "You agree that GeForce or Titan SOFTWARE: (i) is licensed
  for use only on GeForce or Titan hardware products you own, and (ii) is not licensed for datacenter
  deployment."
- **Why it matters here.** The plan's estimates assume the first proofs on rented RTX 5090 cards
  (`plan/ARCHITECTURE.md`, "Size and cost"), a GeForce product. A rented card is not owned by the one who rents
  it, and a rental host may count as a data centre, although section 1.1 of the same licence allows
  "infrastructure you own or lease" in general.
- **What was done.** Both NVIDIA texts were read again for anything that limits where, or on what hardware, the
  software may run: the driver licence in full (sections 1 to 20), the agreement and supplement of the CUDA
  licence in full; the third-party licences attached to the CUDA licence were only searched. Apart from the
  condition that the hardware be NVIDIA's (section 2.1 of each), nothing else of that kind was found. Section 2.7
  of the driver licence forbids renting out the software or offering "commercial hosting services" with it,
  which concerns whoever offers a host. The CUDA licence has no clause on data centres, rented hardware or the
  product line of the card. The clauses are quoted in `research/evidence/sp1-findings.md`, section H1, and
  printed by a second block of commands in `research/runs/M0-exit-test.md`, section 1, recorded in a fresh clone
  at commit `02827a6`.
- **Not established.** Whether section 2.8 reaches the driver on a rented Linux host; who is bound there, the
  provider who installs the driver or the tenant who uses it; what counts as "datacenter deployment". The licence
  defines none of these, and it may depend on where the host's driver came from: the CUDA licence, which has no
  clause like section 2.8, says it applies to "the NVIDIA Display Driver" delivered with the toolkit as well.
  Nothing was asked of NVIDIA or of a lawyer; this is a reading of the text, not legal advice.
- **The stop rule of M0 did not fire.** It reads "the GPU prover's licence does not allow this use", and the
  alternatives it names are other zkVMs; the limit is in NVIDIA's driver terms, not in SP1's licence. Whether the
  GPU provers of the other five zkVMs can run without that driver was not checked. The question behind it is one
  of direction.
- **What follows for M5.** Before any GPU is rented, the choice of card is checked against section 2.8. SP1's
  material names cards outside the GeForce line (the A100 and the H100 on its hardware page; "Hopper" and
  "Blackwell data center" among the examples in `sp1-gpu/README.md:13-14 @d83ed91`), and section 2.8 names only
  GeForce and Titan. For such a card the published SP1 rate in the GPT-2 estimates does not apply as it stands:
  the measured SP1 rates on one are for the previous generation (SP1 5.2.3 on an L40S; `docs/01-baseline.md`,
  section 3.4). No estimate was changed: `model/designs.py` and every figure it prints are as before.
- **A smaller correction.** `docs/06-sources.md` called the driver licence an undated page; it ends with the mark
  "(v. February 25, 2025)", and the CUDA licence is headed "Last updated: January 26, 2026". Both are now printed
  by the transcript.

## 22 Nov 2026: milestone M1, the integer GPT-2

**The exit test passed and the stop rule did not fire.** `specs/SPEC-0003-integer-gpt2.md` is written
(Draft). The NumPy and the native Rust forward pass agree bit for bit on the 20 prompts. The fidelity
report is produced: the integer model has the float model's top token at 1,050 of 1,070 positions,
98.13 % (counts measured, percentage derived). Transcript with every command:
`research/runs/M1-exit-test.md`. The work was done on 21 and 22 Nov 2026. No zkVM, proof or GPU was
involved; these are measurements of this project's own programs on one laptop.

### Method

- Set-up first, and the ignore rules before any download: a Python environment under `convert/.venv` made by
  `uv` from a tracked lock file; GPT-2 124M from Hugging Face at a pinned revision as `model.safetensors` (never
  a pickle file) into the ignored `attachments/raw/gpt2/`, each file checked against a SHA-256 written in
  `scripts/m1-setup.sh`. PyTorch has a package for the system's Python 3.14, so no other interpreter was
  installed.
- Decision P-7 (reuse a published integer scheme or define one) was taken in two steps: a short look for a
  published scheme that fits (`research/evidence/integer-schemes.md`; about half an hour, an estimate of the time
  spent, not measured), then a scheme defined here (decision D-008).
- The scheme was built in NumPy first, because fidelity is cheap to learn there. An attempt is a complete scheme
  measured on the prompt set against the published model run unchanged in PyTorch. The prompt set is 20 prompts
  written for this repository, 1,070 tokens; the calibration text of the converter is 12 other passages, also
  written here, 761 tokens. Choices between attempts were made on the calibration text, not on the prompts.
- Tests before the Rust code: test vectors for each primitive, written with plain Python integers, and three
  small synthetic models with every logit from the NumPy reference. A second Python implementation in plain
  integers checks the NumPy one, since NumPy would not report an overflow.
- Rust: `crates/model` (`no_std`, no floating point, every matrix product behind one trait) and `crates/host`
  (the command `intgpt2`), written against the vectors and the synthetic models, then run on the real model.
- The transcript was recorded twice in fresh clones, at commits `5943b2d` and `f5b51f7`, following only the
  written commands; the second is the one in the file, with the derived figures of `model/m1_runs.py`. Counts,
  digests and percentages were the same in both. Machine: Apple M4 Pro, 14 cores, 24 GB, arm64 macOS.

### Findings

1. **P-7 is decided: a scheme defined here** (D-008). None of the published schemes that were read could
   be taken whole: each needs training or fine-tuning, or targets another kind of model, or is not defined
   exactly enough to be implemented twice with the same integers. The parts of the scheme are known
   techniques.
2. **Attempt 1: 855 of 1,070 positions, 79.91 %** (counts measured, percentage derived). This was the
   scheme as `plan/ARCHITECTURE.md` sketched it, with wider activations: every matrix int8 with one scale
   per row, the embedding matrix included, which GPT-2 also uses as its output head. Below the 80 % of
   the stop rule. Its greedy replies of 16 tokens equalled the float model's for 1 of 20 prompts. The run
   that first gave this figure was not kept; the converter keeps the variant behind `--head plain`, and
   the transcript measures it again with the same result (section 6).
3. **Where attempt 1 lost.** A floating-point experiment on the calibration text, with one kind of matrix
   at a time replaced by its int8 version, compared with the unchanged float64 copy over 761 positions:
   with one kind of block matrix as int8, 749 to 754 positions kept their top token; with only the
   embedding matrix, 630; with the embedding matrix after removing its mean row and scaling every column
   to largest entry 1, 753 (measured; transcript, section 7; `convert/intgpt2/ablate.py`). The mean row
   adds the same amount to every logit of a position, so the head can leave it out; the column factors
   move into the last LayerNorm, and the embedding undoes both with one multiplier per column and the mean
   row added to the position table. Scaling the columns of the other matrices the same way was tried on
   the calibration text and did not help; those runs were not kept and no figure from them is quoted.
4. **Attempt 2: 1,050 of 1,070 positions, 98.13 %** (counts measured, percentage derived): the scheme of
   SPEC-0003, which is attempt 1 with the embedding matrix stored as in finding 3. That is 195 more
   agreeing positions, 18.22 percentage points (derived, `model/m1_runs.py`). Per prompt 93.62 % to
   100 %. Greedy replies of 16 tokens: identical for 15 of 20 prompts, 287 of 320 reply positions with
   the same token, 286 of 320 matched leading tokens (measured). The stop rule needs two attempts below
   80 %, so it did not fire. No third scheme was measured on the prompt set.
5. **The two implementations give the same integers.** For the 20 prompts, NumPy and Rust print the same
   SHA-256 of all logits of every prompt, 53,774,990 logits, and of the residual stream after the
   embedding and after every half block, 500 digests; the same for the greedy replies and for one
   sequence of 1,024 tokens, 51,463,168 logits (measured). On the synthetic models every logit is compared
   as a number, and the Rust tests also run in a build with overflow checks.
6. **The forward pass is defined for every valid weights file.** The specification bounds the values
   inside the forward pass below 2^63 from the clamps and the types alone: section 9 of SPEC-0003 lists
   the 20 that can be largest, and `model/m1_products.py` computes each bound and checks that it fits a
   signed 64-bit integer (derived, `python3 -I model/m1_products.py`). One synthetic model fills every
   array with random values over its valid range; NumPy, Rust with overflow checks and plain Python
   integers agree on it.
7. **The hinted products are the ones `model/designs.py` assumed.** Seven kinds; 195,674,624 results for
   a request of 512 + 512 tokens, which is the script's count; every result within int32 (derived,
   `model/m1_products.py`). What differs from what `specs/SPEC-0002-checked-matmul.md` had in mind is the
   width of the operands: activations of up to 14 bits, not int8. `model/designs.py` was not changed and
   prints what it printed before.
8. **The weights file is 128,057,104 bytes** (measured), 3.0 % more than the 124.3 MB the estimates took
   for the weights (derived). The M0 projection for hashing the weights in the guest moves from
   4.23 x 10^8 to 4.36 x 10^8 cycles (projected, `model/m1_products.py`). `plan/ARCHITECTURE.md`,
   `docs/04-zkvm-choice.md` and `docs/FAQ.md` said 124 MB and now give the measured size.
9. **No calibrated format was exceeded on the prompt set.** Over all passes of the fidelity report no
   query, key, value, residual value or GELU input hit a clamp; 11 activations did (counts measured;
   transcript, section 5). Those 11 are in the last step of `Quantise`, where rounding can lift the
   largest entry of a row one above the bound. By how much a clamp changed a value was not measured:
   the program counts changed values only.
10. **Speed.** The Rust command took 1.74 s for the 20 prompts and 1.65 s for the 1,024-token sequence,
    with logits at every position, on 14 threads (measured by the program, one run each). The exit test
    took 119.25 s and the whole test suite 158.20 s once built (measured, one run each; transcript,
    sections 6 and 8).
11. **`crates/model` compiles for SP1's guest target** (`riscv64im-succinct-zkvm-elf`), with the compiler
    of the `succinct` toolchain that SP1 6.10.0 installs and two of the flags SP1's own build passes,
    `-C passes=lower-atomic` and `-C panic=abort` (read in `crates/build/src/command/utils.rs` at commit
    `d83ed91`). SP1's build passes more: a link argument, a configuration flag for `getrandom` and two
    scheduling flags for LLVM; they were left out because a library is compiled here and nothing is
    linked. The crate was not run in a guest.

### What was installed, and what changed

Measured (transcript, sections 1 and 8), sizes as `du` prints them: `convert/.venv` 24M with NumPy alone, 780M
with PyTorch, transformers, safetensors and their dependencies after the set-up and 815M after the tests (`uv`'s
cache outside the checkout was not measured); `attachments/raw/gpt2/`, six files, 531M, of which
`model.safetensors` is 548,105,171 bytes; `out/` 244M after the exit test. Nothing with `sudo`, no run near the
two-hour limit. New: the specification, `convert/`, `crates/model`, `crates/host`, `tests/`,
`scripts/m1-setup.sh`, `scripts/m1-exit-test.sh`, `model/m1_products.py`, `model/m1_runs.py`, the transcript and
`research/evidence/integer-schemes.md`; D-008 recorded (P-7 settled); the documents brought up to date.

### Not done, and limits

- One machine, arm64 macOS. The converter uses floating point and may write a weights file that differs in a few
  integers on another machine; not tried. The integer forward pass has no such step.
- The fidelity figure is from 20 short English prompts written here. It is not the fidelity figure of the
  inference-proofs benchmark and must not be compared with figures from it. No confidence interval, no longer
  text, no measure of the distance between the two probability distributions.
- The specification has not been read by a second person, and there is no third implementation yet. The search
  for a published scheme was short, and no paper was read in full.
- Nothing was measured about the cost of the scheme in a guest. Wall times are single runs.

### Questions of direction

- What level of fidelity is acceptable, and on which measure and text (Q22). The 80 % is a working
  threshold of the build plan.
- Whether the weights file should stay one file bound by one SHA-256, now that its size and layout are
  known (P-8). It holds 4,525,008 bytes of int32 arrays besides the int8 matrices, and the embedding
  reads only the rows of the tokens that occur.
- Whether the fixed formats of queries, keys and values from a short calibration text are acceptable for
  a statement about arbitrary prompts, since a text outside their range is clamped without notice.

## 22 Nov 2026: the M1 record corrected after an audit

An audit of the M1 branch, from clean checkouts, found the faults below. None is in the programs, no measured
figure changed, and the result of the exit test stands. Only the output of one script was recorded again.

- **The bounds of SPEC-0003, section 9, now come from a script.** The section stated the largest magnitudes of
  the intermediate values in a table with no grade and no script, and finding 6 above and section 1 of the
  specification rest on them. `model/m1_products.py` now computes each bound from the constants of the
  specification, the limits of the header and the validity rules, prints it, and stops with an error if one does
  not fit a signed 64-bit integer. Section 9 quotes that output, graded derived. What differs from the first text
  (`git show 3d27fd2:specs/SPEC-0003-integer-gpt2.md`):

  | | First text | Now (derived, `python3 -I model/m1_products.py`) |
  |---|---|---|
  | Rows | 12 | 20: added are the embedding sum, the sum behind the mean, `var`, `n[j]`, `o[j]`, `out[i]`, `x[t][j] + r[j]` and `S[j] * SCORE_M[h]` |
  | Embedding product (4.2) | 2^55 | below 2^62, because the row now includes the rounding term of `rshr`, at most 2^61; the product itself is below 2^55 |
  | `c[j] * inv` (4.3) | 2^57 | below 2^58, for the same reason |
  | `n[j] * G[j]` (4.3) | about 2^52 | below 2^52, from a stated bound on `n[j]` |
  | Input of `Quantise` plus rounding (4.4) | `o[j]` plus 2^29, no figure | below 2^44 |
  | The other figures | | the same power of two, as "below 2^n" or as the exact power |

  The bounds of the first text hold. The script also evaluates the bounds of the seven matrix products for every
  header the specification allows, and none is above 2^31 - 1 (derived). The rows of the table were listed by hand
  from section 4; the script checks the arithmetic, not that the list is complete, and section 9 says so.
- **One block of the transcript recorded again**: the output of `python3 -I model/m1_products.py` in section 7,
  in a fresh clone at commit `19eb664`; the lines it printed before are unchanged. Between `f5b51f7`, where the
  rest was recorded, and `19eb664`, the only file changed that is not a document is that script
  (`git diff --stat f5b51f7 19eb664`).
- **Sentences corrected.** `plan/ROADMAP.md`'s phase table still said that M1 was next. `README.md` said the
  repository tracks nothing derived from the weights, and `tests/README.md` that nothing under `tests/` comes from
  GPT-2's weights or vocabulary files. Tracked are: SHA-256 digests of the downloaded files, of the integer
  weights file and of the converted model's logits and top tokens; the converted model's greedy replies to the 20
  prompts as token ids, which are content created with GPT-2; the token ids of this repository's own prompts and
  calibration text; and the counts of the transcript. Not tracked: the weights, the vocabulary files, the integer
  weights file, the output of the float reference. In `docs/06-sources.md` the M1 section had stood inside the SP1
  list.
- **Finding 9 above claimed more than was measured.** It said that 11 activations hit a clamp "by one unit" and
  graded the sentence measured; the program counts the values a clamp changed, not by how much. Reworded.
- **"About half an hour" had no grade.** It is now labelled an estimate of the time spent wherever it stands, and
  no longer attributed to `plan/ARCHITECTURE.md`, which set no time.
- SPEC-0003 stays Draft, and no integer it defines changed. `model/designs.py`, `model/model.py`,
  `model/m0_sp1.py` and `model/m1_runs.py` are unchanged, and so is every figure they print.

## 22 Nov 2026: milestone M2, the plain guest

**The exit test passed.** The guest's output equals the native output bit for bit on a request of
16 + 16 tokens; its cycle count is recorded: 24,147,804,228 cycles (measured); and its instructions per
multiply-add are set beside the 4.9 to 7 of `docs/01-baseline.md`: 7.010 in the products of an int8
matrix with activations (derived). Transcript with every command: `research/runs/M2-exit-test.md`. No
stop rule of `plan/BUILD-PLAN.md` applies to M2. Everything ran in SP1's local executor on one laptop:
nothing was proved, no GPU was used, and these are measurements of this project's guest program, not a
benchmark of SP1.

### Method

- Read first, at SP1 6.10.0 (commit `d83ed91`), in the clone kept under the ignored `attachments/raw/` and never
  built: the cycle tracker, the guest's input and output calls, its allocator, the execution report, the options
  of the executor and of `sp1-build` (`research/evidence/sp1-findings.md`, section H8).
- Tests before the guest: the native reference of a request and its request file in `crates/host`, checked
  against a pass made position by position, and the encoding of a claim in `crates/claim`; then the guest, against
  the native reference on the three synthetic models of `tests/fixtures/`, with the claims it must refuse; then
  the real model.
- The guest computes with `crates/model` unchanged. It wraps the trait `Products` to put the markers of SP1's
  cycle tracker around every matrix product, so each cycle of the forward pass falls into a product or into the
  stretch after one.
- The request: the first 16 tokens of prompt `p01` of the tracked prompt set, and the greedy reply of 16 tokens
  that the integer model writes to them natively (`tests/requests/gpt2-16x16.txt`).
- An estimate was printed before the guest was first run on GPT-2 (`python3 -I model/m2_guest.py --estimate 16
  16`): 2.39 x 10^10 to 2.42 x 10^10 cycles and 3.9 to 6.6 minutes, from the dimensions, the 7 instructions of
  the inner loop as read in the guest's disassembly, and the rates of the M0 run. Requests of 1 + 1 and 4 + 4
  tokens were run first to watch the executor's memory.
- The transcript was recorded in fresh clones by the written commands: sections 1 to 4 at commit `d17e808`,
  which holds every program and script; section 5 (the whole test suite, which runs `model/m2_guest.py` on the
  transcript) at `da453ca`, which differs in documents only; section 6, the script's output on the finished
  file, compared line for line with a third fresh clone at `f2ea571`. Machine: Apple M4 Pro, 14 cores, 24 GB,
  arm64 macOS.

### Findings

1. **The guest computes what the native code computes.** On the request of 16 + 16 tokens the SHA-256 of
   the 804,112 logits at the 16 positions that predict a reply token is the same in the guest and in the
   native command, the guest commits the claim it was given, and it accepts the reply (measured). The
   guest reaches the logits in three calls of the forward pass with the single-threaded products, the
   native command in one call with the threaded ones. On the synthetic models every request of the tests
   passes the same comparison, and the guest stops on a wrong reply token (first, middle and last), on
   another commitment, a changed weight byte, another semantics identifier, mode checked, a token id
   outside the vocabulary, too many positions, and bytes that are not a claim (measured: the tests of
   `crates/sp1`).
2. **Cycles and gas of the run:** 24,147,804,228 cycles and 23,056,097,599 PGU (measured), 0.955 PGU per
   cycle (derived). The estimate made before the run was 2.39 x 10^10 to 2.42 x 10^10 cycles; the run is
   inside it.
3. **Where the cycles go** (regions measured with SP1's cycle tracker, shares derived): 97.26 % in the
   seven kinds of matrix product; 1.81 % hashing the weights file; 0.07 % loading it; 0.71 % in the
   forward pass outside the products; 0.05 % in the arg-max; 0.11 % in the digest of the logits, which is
   a test aid and not part of the claim of SPEC-0001.
4. **Instructions per multiply-add.** The request has 3,345,199,104 multiply-adds (derived from the
   dimensions, `model/designs.py`). The products of an int8 matrix with activations took 7.010 cycles
   per multiply-add, all seven kinds 7.021, the whole run 7.219 (derived). The inner loop is
   `lb, lw, mul, add, addi, addi, bne`: the plain loop of `docs/01-baseline.md`, 7.000, with one byte
   load replaced by a 32-bit load. The compiler did not unroll it, and the 4.875 of the hand-unrolled
   kernel has no measured counterpart, because that kernel was not built into the guest. The two do not
   measure the same thing (int8 x int8 against int8 x up to 14 bits; an inner loop against whole product
   calls; two compilers); `docs/01-baseline.md`, section 5, says what differs. The attention products
   take 10.209 (scores) and 10.950 (weights times values) cycles per multiply-add and are 0.43 % of the run
   (derived).
5. **A first figure for Q1:** 19.77 cycles per nonlinear value (derived): the 182,177,478 cycles outside
   products, both hashes and loading, over the 9,213,712 nonlinear values that `model/designs.py` counts
   for this request. The assumption is 5 to 40. The figure is from untuned code and a short request; M3
   measures it for the checked guest. `model/designs.py` is unchanged.
6. **Projection of the request of 512 + 512 tokens in this guest:** 8.60 x 10^11 cycles (projected), 1.52
   times the 5.67 x 10^11 that `model/designs.py` estimates for design 1. The estimate takes the
   hand-unrolled int8 kernel, 4.875 instructions per multiply-add, and nothing else. It was not replaced:
   the run measures another kernel on other operands. The request was not run: at the measured executor
   rate it would take 2.4 hours (projected), over the two-hour limit of the build plan.
7. **Hashing the weights file costs what M0 projected, in cycles:** 436,195,624 (measured), 3.406 per
   byte (derived), against a projection of 4.36 x 10^8. At the M0 rate it is 7.0 % of the run's reported
   gas and 1.8 % of its cycles (projected and derived).
8. **Executor.** The run of 24,147,804,228 cycles took 245.1 s, which is 9.85 x 10^7 cycles per second
   with gas estimation (the time measured, the rate derived), and had a peak memory footprint of 5.30 GB.
   Runs of 1,928,693,396 and 6,358,752,199 cycles, the requests of 1 + 1 and 4 + 4 tokens, peaked at
   4.85 and 4.86 GB: the footprint does not grow with the length of a run, which M0 had left open. With gas
   estimation off the request of 16 + 16 tokens took 235.1 s and 0.69 GB (measured, one run each;
   transcript, sections 2, 4 and 6). SP1's cycle tracker needs the feature `profiling` of `sp1-sdk`; a
   pair of markers costs 6 cycles (measured).
9. **The test suite.** `scripts/test-all.sh` took 412.44 s once built, of which the M0 exit test printed
   38 s for itself, the M1 exit test 119 s and the M2 exit test 249 s; with `--quick`, which skips those
   three, 7.26 s once built and 135.51 s as the first run in a fresh clone, where it compiles the SP1 SDK
   twice (measured, one run each; transcript, section 5). Inside the suite the M0 exit test's
   hash-and-sum over 100 MB had a peak memory footprint of 9,854,525,072 bytes, more than the
   9,238,830,280 bytes that were the largest of M0's own transcript (measured).
10. **The guest's ELF is not the same in every checkout.** It holds the path of the checkout it was built
   in, in four strings (measured: `strings` and `grep -c`, transcript, section 5). The cycle counts were
   the same in every recorded run. A reproducible build, which a verifier needs for the program identity,
   was not attempted.
11. **The packed kernel of `docs/01-baseline.md` does not fit the integer GPT-2 as written:** its fields
   hold 21 bits, and one offset product of an int8 weight and a 14-bit activation can reach 8,355,330
   (derived). In SP1's cost table the wider activation does not make the loop dearer: a 32-bit load is 44
   columns, a byte load 47 (read at `d83ed91`).

### Corrections carried over from the verification of M1

- **A projected figure changed in its third digit.** `model/m1_products.py` printed 1.63e+09 PGU for hashing the
  weights file in the guest, from two figures that `model/m0_sp1.py` prints rounded to three digits. It now takes
  the per-byte rates of the M0 run unrounded and prints 1.62e+09; `docs/05-open-questions.md` and section 7 of
  `research/runs/M1-exit-test.md` now say 1.62 x 10^9 (that block recorded again at `d17e808`; every other line
  came out the same). No other figure of M1 changed.
- `model/m1_products.py` and `model/m0_sp1.py` import the count of hinted values from `model/designs.py`, which
  takes the request as parameters; each prints what it printed before, apart from the figure above.
  `scripts/m1-exit-test.sh` runs with `pipefail`, and its check that SPEC-0003 says Draft now fails if it does
  not. SPEC-0003, section 6, says "covers" where it said "binds": the specification makes no security claim.

### What was installed, and what changed

Nothing outside the checkout, nothing with `sudo`. In a checkout that has run everything (transcript, section 5):
`crates/sp1/target` 1.4G, the SP1 SDK compiled once more with its feature `profiling`, and `crates/guest/target`
188M; cargo's own cache was not measured. The longest single run was the request of 16 + 16 tokens, 245.79 s.
New: `crates/claim`, `crates/guest`, `crates/sp1`, `model/m2_guest.py`, `scripts/m2-exit-test.sh`,
`scripts/m2-extra-runs.sh`, `tests/requests/gpt2-16x16.txt` and the transcript; the documents brought up to date.
No guess in `model/designs.py` was replaced: what M2 measured is another kernel on other operands than its design
1 estimate assumes, and a first figure, from another guest, for its instructions per nonlinear value.

### Not done, and limits

- Nothing was proved; cycle counts and prover gas are what SP1's executor reports. One request, 32 positions,
  one machine; wall times and memory are single runs. The request of 512 + 512 tokens was not run in mode plain;
  its figure is a projection.
- The guest was not tuned (the inner loop as compiled, the loops position by position, the weights hashed with
  SHA-256). No unrolled, blocked or packed variant was built, so nothing here says what a tuned design 1 would
  take.
- SP1's cycle tracker gives cycles, not gas: how the prover gas divides between products and the rest was not
  measured. The guest build is not pinned to the point of a reproducible program identity.
- The public values hold a digest of the logits that only the tests need. The forward pass also runs at the
  position of the last reply token, which the statement of SPEC-0001 does not need: one position of 32 here.
  The encoding of the claim is the one of this build; SPEC-0001 still leaves it open.

### Questions of direction

- Whether design 1, as the baseline that design 2 is compared with, should stay the loop as compiled, 7
  instructions per multiply-add, or be given the hand-unrolled loop of its estimate, 4.875. It changes
  the ratio of design 2 to design 1 that the build is meant to measure, not design 2.
- Whether the mode belongs in the public values, as built, and whether the forward pass should skip the
  last reply position.
- P-8 is still open: the guest hashes the weights with SHA-256, 7.0 % of this run's reported gas at the
  M0 rate (projected).

## 22 Nov 2026: milestone M3, the checked guest

**The exit test passed.** The request of 16 + 16 tokens of milestone M2 passes in mode checked: the guest
computes no matrix product, takes 3,829,264 results from hints, checks them, and commits the digest of
the logits that mode plain and the native code give. Its cycle count is recorded: 3,260,186,740 cycles
and 4,557,022,592 PGU (measured), against 24,147,804,228 and 23,056,097,599 in mode plain. The measured
cycles per multiply-accumulate of the check and per other value replace the guesses in
`model/designs.py`. Transcript with every command: `research/runs/M3-exit-test.md`. The stop rule of M3
(checked mode above 2.6 x 10^11 cycles for the full request) did not fire: the full request was run and
took 22,108,731,834 cycles (measured). Everything ran in SP1's local executor on one laptop: nothing was
proved, no GPU was used, and these are measurements of this project's guest program, not a benchmark of
SP1.

**No security claim is made.** `specs/SPEC-0002-checked-matmul.md` stays a draft; its section 9 is a
sketch. The tests show that honest hints pass and that the changed hints they try are rejected.

### Method

- Read first, at SP1 6.10.0 (`d83ed91`), in the clone that is never built: where an input buffer lands in the
  guest's memory and how it is aligned, the limits of the input region and of the guest's memory, what happens
  when a guest reads past its input, how `SP1Stdin` takes a buffer, and the memory limit of the portable executor
  (`research/evidence/sp1-findings.md`, section H9).
- Tests before the guest. A second implementation of the check in plain Python integers and hashlib
  (`convert/intgpt2/checkref.py`) wrote the vectors `tests/vectors/check.txt` and, with the NumPy forward pass,
  the digests of the hints of every request of the synthetic models (`tests/fixtures/*.hints.txt`); it also runs
  mode checked as a whole on those models. Then `crates/check` against the vectors, natively on the synthetic
  models, then the guest, then the real model.
- The estimate for the full request was made by hand before it was run, from the rates of the first run of
  16 + 16 tokens: about 2.2 x 10^10 cycles and four minutes in the executor (no command recorded it).
  `python3 -I model/m3_checked.py --project`, written afterwards, prints the same method: 2.286 x 10^10 cycles
  without the test digest (projected). The run then went up in steps (64 + 64, 256 + 256, 384 + 384 during
  development, not recorded, and 512 + 512), with the memory of the executor read after each.
- Recorded as at M2: the code committed first (`2500e3c`), the exit test and the further runs recorded in a fresh
  clone of that commit, the whole suite in a second fresh clone. (This describes the first recording only. The
  build of the guest was corrected afterwards and the record made again twice, from commits `bbdcc00` and
  `5a35ee1`: the entry on the correction of M3 below.)

### What was built

- `crates/check` (new; `no_std`, no unsafe code): arithmetic in the field 2^61 - 1 with lazy reduction in 128-bit
  integers; the seed, a SHA-256 of a tag, the model commitment, the semantics identifier, the prompt, the reply
  and the digest of all hints; two challenge vectors per check, every entry drawn on its own from a hash of the
  seed and a label of the check; the check of a product with a weight matrix and the two attention checks with
  their running sums; `Checked`, the implementation of `Products` that copies each result from the hints and
  checks it; the calls of the forward pass for a request; and `Recording`, which writes the hints.
  `crates/model/src/forward.rs` did not change.
- State across the three calls of the forward pass: the pass over a weight matrix is made at the first product
  with that matrix and kept (one pass per matrix, which the tests count), and the running sums of the attention
  checks go on from call to call.
- The guest in mode checked, in the order of `plan/ARCHITECTURE.md`: claim, weights and their hash, all hints and
  their hash, the seed, the forward pass with every product checked, the arg-max rule, the public values. It
  requires the exact number of hints and that all are used.
- `intgpt2 witness`, `intgpt2 check` and `intgpt2-sp1 execute --mode checked`; `specs/SPEC-0002-checked-matmul.md`
  rewritten as a description of what was built (still Draft); `model/m3_checked.py`, `model/m3_bounds.py` (the
  bound of every sum of the check) and `model/guest_loops.py` (the inner loops, from the disassembly, with the
  `llvm-objdump` of the `succinct` toolchain installed at M0). Nothing was installed.

### What was measured

All from `research/runs/M3-exit-test.md`; derived figures from `python3 -I model/m3_checked.py`. One
multiply-accumulate is one term of a sum of a check with both challenges: an integer times two field
elements.

| | 16 + 16 tokens | 512 + 512 tokens | Grade |
|---|---|---|---|
| cycles, mode checked | 3,260,186,740 | 22,108,731,834 | measured |
| prover gas reported | 4,557,022,592 PGU | 31,330,818,140 PGU | measured |
| mode plain | 24,147,804,228 cycles (M2); 24,116,716,849 with the guest of M3 | 8.60 x 10^11 cycles, not run | measured; projected from the M2 run |
| plain over checked, cycles | 7.41 | 38.9 | derived; the second from a projection |
| hinted values | 3,829,264 | 195,674,624 | measured, and derived from the dimensions |
| per multiply-accumulate: pass over a weight matrix | 19.025 | 19.025 | derived |
| per multiply-accumulate: per-token sums | 18.020 | 18.017 | derived |
| per multiply-accumulate: attention checks | 26.551 | 19.863 | derived |
| per hinted value, hashed and copied | 15.14 | 15.13 | derived |
| per other value | 19.52 | 19.08 | derived |
| hashing hints and weights, share of cycles | 14.98 % | 14.03 % | cycles measured, share derived |
| the same, share of the reported gas | 39.91 % | 36.87 % | projected from the M0 gas rate |
| wall time of the execute call | 37.1 s | 222.6 s | measured, one run |
| peak memory footprint | 5.69 GB | 11.98 GB | measured, one run; GB derived |

1. **Design 2 works as designed on this model.** With every product hinted and checked the guest gives
   the logits of the plain guest and of the native code, bit for bit, on both requests.
2. **The estimate held, by parts that moved both ways.** `model/designs.py` had 1.28 x 10^10 to
   2.60 x 10^10 cycles for the full request. The run without the digest of the logits that only the
   tests need is 21,236,730,778 (derived). The multiply-accumulate costs 18 to 20 cycles where 15 was
   guessed; the hints 2.96 x 10^9 cycles where 10^9 was guessed; hashing the weights and deriving the
   challenges had no term; the other values cost 19.08 each, inside the guessed 5 to 40.
3. **The M0 spike was right about the loop.** 19 cycles for an int8 with two field elements; the real
   pass over the weights takes 19.025. The loops are as the compiler left them: 19 and 18 instructions
   (`model/guest_loops.py`).
4. **What is not a product is the largest part:** 38.08 % of the cycles of the full request. The
   per-token sums are 14.43 %, the pass over the weights 10.63 %, the two attention checks 9.15 % and
   7.82 %, hashing the hints 12.06 %.
5. **In prover gas, binding by SHA-256 is over a third of the run** (projected), against a seventh in
   cycles. P-8 is not decided; the figures are beside it in `plan/DECISIONS.md`.
6. **The executor's memory grows with the hints:** 5.69, 6.10, 11.21 and 11.98 GB of peak memory
   footprint for 15, 65, 316 and 783 MB of hints (measured, one run each), on a machine with 24 GB.
7. **Half of the attention weights of the full request are zero:** 38,404,921 of 75,571,200 (measured,
   native run). It does not matter to the check, which sums over all of them.

### The test suite

`scripts/test-all.sh` has twelve steps now; `--quick` skips the last four (the full-size M0 runs and the M1, M2
and M3 exit tests). Recorded in a second fresh clone (`research/runs/M3-exit-test.md`, section 5; measured, one
run each): the quick tests take 146.43 s as the first run in a fresh clone, which compiles the SP1 SDK twice, and
16.06 s once built; the whole suite 471.00 s once built, of which the M0 exit test printed 36 s for itself, the M1
exit test 118 s, the M2 exit test 251 s and the M3 exit test 49 s. `scripts/m3-extra-runs.sh`, the runs up to
512 + 512 tokens, is not part of the suite and took 653 s. (Times of the third recording; the entry below says why
there is more than one.) The M2 exit test now runs the guest of M3, whose mode plain takes 24,116,716,849 cycles
for the request of 16 + 16 tokens where the guest of M2 took 24,147,804,228 (both measured).

### What changed in the documents and scripts

- `model/designs.py` no longer holds guesses for the cost of the check, of the hints and of the other values of
  GPT-2: it reads the measured rates from the record through `model/m3_checked.py`. Its formula for design 2
  gained two terms that the built guest does, hashing the weights file and deriving the challenges. For Llama 3.1
  8B the rates of the check and of the hints are used as a projection (same field arithmetic and hash), and the
  cost per other value stays the assumption of 5 to 40, with the GPT-2 figure beside it. The guesses it replaced
  (15, 10^9, 1.5 x 10^10) stay under the names `GUESS_...`, so that `model/m0_sp1.py` and `model/m2_guest.py`
  print what was estimated at their milestones.
- Figures moved in every document that quoted them: design 2 for Llama 3.1 8B from 1.5 x 10^5 to 2.7 x 10^5 at the
  fastest published rate to 2.05 x 10^5 to 3.33 x 10^5, the summary "about 10^5" to "2 x 10^5 to 3 x 10^5"; GPT-2
  from an estimate of 27 to 55 GPU-minutes at SP1's published rate to 47 minutes from the measured cycles. Design 3
  and design 4 figures did not change.
- Carried over from the verification of M2: rates graded derived where a sentence called them measured; the inner
  loop has a command that prints it; the executor's memory in the M2 runs is described as single runs that vary;
  the 9,854,525,072 bytes of the M0 case inside the M2 suite stand beside the other figures for that case.

### Not done, and limits

- Nothing was proved; cycle counts and prover gas are what SP1's executor reports. One model, one machine; wall
  times and memory are single runs.
- No security argument, and no tamper test on GPT-2 124M: the wrong hints tried are on small synthetic models.
  The full set is milestone M4.
- Design 1 was not run on the full request: the factor of 38.9 compares a projection with a measurement.
- Nothing was tuned: the loops are as compiled, the running sum of the scores check is reduced at every step (50
  instructions per entry), the code outside the products is that of M1, the hash is SHA-256.
- SP1's cycle tracker gives cycles, not gas: the gas of the hashes is projected from the M0 rate, and how the rest
  of the gas divides was not measured.
- The guest build is not pinned to the point of a build that is the same on every machine (the entry below).
- A failed check is a panic, exit code 1; SP1 uses exit code 3 for a prover's bad input. Not looked into.
- The public values still hold the digest of the logits that only the tests need: 3.94 % of the cycles of the
  full request.

### Questions of direction

- P-8: how weights and hints are bound, now that the working choice is measured at over a third of the
  reported gas.
- Whether to tune what is not a product, the largest part of design 2 on this model, before M5.
- Whether the comparison with design 1 should use the loop as compiled or a tuned one (open since M2).
- Whether a failed check should halt with SP1's exit code for a prover's bad input, and what the exit
  code is to mean for a proof.
- Q8 and Q9: the security argument for the check, which the measurements do not touch.

## 22 Nov 2026: milestone M3 corrected after its verification: the guest program and the folder of the checkout

**What was wrong.** The record of M3 gave the prover gas of every run to the last digit, as measured. A
check of the record, made from clean checkouts by following its commands and not recorded in this
repository, got another last digit for three of the four requests in mode checked, with the same cycles,
regions, opcode counts and digests. The record had mentioned such a difference itself, as an observation
without a recorded run, and had left it at that. The exit test still passes; no cycle count and no
derived rate was wrong. What was wrong is that a measured figure could not be reproduced by its own
commands.

**The cause.** Read at SP1 6.10.0 (`d83ed91`; `research/evidence/sp1-findings.md`, section H10): besides
the row of its opcode, an instruction costs a row of SP1's table `StateBump` when it is not a branch or
a jump and execution runs on from it into the next 2^16 bytes of code. So the reported gas depends on
which instruction lies at the end of such a block, and on how often it runs: the gas is a figure of one
program at its addresses, and the guest was not one program. It depended on the folder it was built in.

**Corrected in two steps**, because the first was not enough. The transcript was recorded again after
each.

1. *The paths in the program* (commit `bbdcc00`). In the guest the read-only data lies in front of the
   code, and the compiler had written the absolute paths of the checkout and of cargo's home into it,
   for the messages of panics. A checkout in a folder with a longer path had longer strings, its code a
   little further on, and another instruction at the end of the block. `crates/sp1/build.rs` now passes
   two `--remap-path-prefix` flags to the compiler of the guest, through the field `rustflags` of
   `sp1-build`'s `BuildArgs`, so that it writes fixed names instead.
2. *The hashes in the names of the symbols* (commit `5a35ee1`). The second recording had two clones
   with two different files of the guest, and when its commands were followed in a third folder the
   program there differed from the recorded one in what SP1 loads as well
   (`research/runs/M3-exit-test.md`, section 8, builds that program in that folder again). The names of
   the symbols hold a hash that cargo hands the compiler for each crate, and for the three crates that
   lay outside the guest's workspace, `model`, `claim` and `check`, and for the guest, the hash differed
   from folder to folder. `crates/guest` now reaches the three through symbolic links inside its own
   folder, which puts them inside its workspace; its `Cargo.toml` repeats the `[workspace.package]`
   keys of the top-level workspace, of which the three are still members by their real paths. Built
   that way the program is the same file, byte for byte, in every folder that was tried.

**Tested, not only read** (`research/runs/M3-exit-test.md`, section 8). The program as it was built
before the correction, built in two folders whose paths have 127 and 135 characters, reports
4,557,022,593 and 4,557,022,592 PGU for the request of 16 + 16 tokens, with the same 3,260,186,740 cycles
(measured). The corrected program, built in three folders, two of those lengths and one with a path of
152 characters, is one file of 204,360 bytes with one SHA-256, and reports 4,557,022,592 PGU in all
three (measured; sections 2, 5 and 8).

**What was built for it.** Tests first, in `crates/sp1/tests/program.rs`: before the first step, a test that the
program holds neither the repository root nor the home directory, cargo's home or rustup's home (it failed on the
program as it was); before the second, tests that the program names the sources of the three crates by their place
in the guest's workspace, that the three links are there, and that the package keys of the two workspaces are equal
(they failed on the program of the first step). `intgpt2-sp1 program` prints the size and the SHA-256 of the
guest's file, and the exit test and the further runs print that line, so a record names the program its figures
belong to.

**The record.** `research/runs/M3-exit-test.md` is now its third recording: sections 1 to 4 in a fresh
clone of commit `5a35ee1`, the rest in a second fresh clone in a folder with a longer path. Its head
lists what differs between the three recordings; the first two stay in the history
(`git show f545b4f:research/runs/M3-exit-test.md` and `git show 12d8518:research/runs/M3-exit-test.md`):

| | First recording | Second recording | Third recording | Grade |
|---|---|---|---|---|
| prover gas, 16 + 16 tokens, mode checked | 4,557,022,593 PGU | 4,557,022,592 PGU | 4,557,022,592 PGU | measured |
| prover gas, 64 + 64 tokens, mode checked | 6,345,161,781 PGU | 6,345,161,780 PGU | 6,345,161,780 PGU | measured |
| prover gas, 256 + 256 tokens, mode checked | 15,235,398,410 PGU | 15,235,398,410 PGU | 15,235,398,410 PGU | measured |
| prover gas, 512 + 512 tokens, mode checked | 31,330,818,141 PGU | 31,330,818,140 PGU | 31,330,818,140 PGU | measured |
| prover gas, 16 + 16 tokens, mode plain, guest of M3 | 23,026,208,459 PGU | 23,026,208,459 PGU | 23,026,208,459 PGU | measured |
| guest program | 205,496 bytes | 204,536 bytes | 204,360 bytes | measured |

Every cycle count, region, opcode count, syscall count and digest is the same in the three recordings.
Wall times and memory are new single runs each time: for the full request 222.6 s and a peak memory
footprint of 11.98 GB now, where the first recording had 221.0 s and 11.93 GB (measured, one run each;
the GB derived). The derived figures that take the prover gas print the same digits as before: the
ratios of mode plain to mode checked, the PGU per cycle, and the shares of the gas that the hashes are
projected to take (`python3 -I model/m3_checked.py`). The table of the entry above and its run times of
the test suite were brought up to the third recording. The suite now also runs the five tests of
`crates/sp1/tests/program.rs`, in step 8 and in the M2 and M3 exit tests.

The two gas figures, the wall times and the memory were corrected wherever they were quoted, and the cause is
written up in `crates/README.md` ("The guest program and the folder of the checkout") and
`research/evidence/sp1-findings.md`, section H10.

**Not done, and limits.**

- Not SP1's reproducible build, which compiles in Docker. Nothing was tried on another machine, operating system
  or build of the toolchain, and no verification key was computed: whether the program has one identity
  everywhere is still open (`plan/ARCHITECTURE.md`, risk 4).
- Why cargo's hash for a package outside the workspace depends on the folder was not read in cargo's source; the
  builds show that it did, and that it does not for the packages now inside.
- The links are symbolic links. A checkout on a system that does not make them, as git on Windows may not, does
  not build the guest. Not tried.
- How many `StateBump` rows a run has is not in SP1's report: the cause is what the source says and what the tests
  agree with, not a count of rows.
- The guests of `spike/m0`, and the guest of M2 in its record, are built as before; whether their gas figures
  depend on the folder in the last digit was not tried.

## 22 Nov 2026: milestone M3, one figure of the earlier recordings left in a note of the record

Corrected: a note in section 3 of `research/runs/M3-exit-test.md` projected the request of 512 + 512 tokens at
268 s in the executor, the figure of the first two recordings (`git show f545b4f:research/runs/M3-exit-test.md`
and `git show 12d8518:research/runs/M3-exit-test.md`, the line "executor time at the rate of this run"). Each
recording takes the rate from its own run, and the third prints 270 s (projected; `python3 -I model/m3_checked.py
--project`). The note now says 270 s; nothing else changed, and the scripts under `model/` print the same. A search
by hand for other values of three or more digits that only the first two recordings held found none in a note:
the rest were comparisons of the recordings named as such, or other figures with the same digits.

## 22 Nov 2026: milestone M4, the tamper tests

**The exit test passed.** In SP1's executor, on GPT-2 124M with the request of 16 + 16 tokens, a changed
weight, a changed prompt token, a changed reply token and a changed hint each make the guest in mode
checked fail: 3, 3, 6 and 15 cases, 27 in all, and each for the reason the change implies. Two more
cases must be accepted and are: the control, and a claim about another model. Transcript with every
command: `research/runs/M4-exit-test.md`. No stop rule applies to this milestone. Everything ran in
SP1's local executor on one laptop: nothing was proved, no GPU was used, and these are tests of this
project's guest program, not a benchmark of SP1.

**No security claim is made.** A case that passes shows that this change was refused. It shows nothing
about changes that were not tried, and nothing about a prover who chooses a wrong value with care.
`specs/SPEC-0002-checked-matmul.md` stays a draft.

**The guest program did not change.** `intgpt2-sp1 program` prints the line of the record of M3,
204,360 bytes and `8b2b9942...bf06`, in both clones of the record, and the control executes the
3,260,186,740 cycles and reports the 4,557,022,592 PGU of milestone M3 (measured). No tamper test
found something the guest accepts and must not.

### Method

- Read first, at SP1 6.10.0 (`d83ed91`), in the clone that is never built: how a panic of the guest ends, what the
  halt commits, how the executor takes the exit code and the guest's standard error, where the exit code enters
  the report, the exit code for a prover's bad input and the comment on what should use it, and which exit codes
  SP1's verifiers accept (`research/evidence/sp1-findings.md`, section H11, with file and line).
- The reason is part of every test. A case passes only if the native run of the guest's steps refuses it for the
  expected reason, the guest ends with exit code 1, it commits no public values, and its panic is raised in the
  expected source file with the expected message, word for word (`stop_faults` in `crates/sp1/src/tamper.rs`).
  The same stopped run is held against other reasons (another position, product, block, the commitment, the count
  of the hints, the top-token rule) and must pass for none (`a_stop_for_another_reason_does_not_pass`).
- Which check a changed hint must fail is not asked of the check: the order of the hints was written out a second
  time from `SPEC-0002`, section 8, alone (`Layout` in `crates/host/src/tamper.rs`). The index of a hinted value
  gives its product, block, head and position, and that check must be the first to fail. A test compares the order
  with the products the forward pass asks for, on every request of the synthetic models.
- The places were chosen natively first, in seconds (`intgpt2 tamper`). The cases are ordered so that the guest
  stops early in the cheap ones: a failed commitment stops it after 13.38 % of the cycles of an accepted run, a
  failed top-token rule after 98.83 % to 99.16 % (derived, `python3 -I model/m4_tamper.py`).
- Recorded as at M2 and M3: the code committed first (`fd0884a`), the exit test recorded in a fresh clone of that
  commit, the whole suite in a second fresh clone.

### What was built

- `crates/host/src/tamper.rs`: `Layout`; `Reason`, the requirement of the guest that a run does not meet, with the
  message the guest must give for it; `Base::cases`, 29 cases made from a request the guest accepts; `native`, the
  guest's steps run natively on changed inputs, naming the first requirement that fails in the guest's order;
  `downstream`, the forward pass with every product taken from the hints and none checked, as three digests;
  `sweep`, which changes hinted values one at a time in four ways. Commands `intgpt2 tamper` and `intgpt2 sweep`.
- `crates/sp1`: every run captures the guest's standard error (SP1 hands over its last 2 KiB) and `parse_panic`
  reads the file, line and message of a panic; `Run::exit_code` returns nothing for a run without gas estimation.
  `intgpt2-sp1 tamper` prints one `CASE` line per case, with the cycles and prover gas the guest ran before it
  ended, and a `TAMPER` line with the counts.
- Tests: `crates/host/tests/tamper.rs`, 11, natively; `crates/sp1/tests/tamper.rs`, 7, in the guest.
  `scripts/m4-exit-test.sh`, step 13 of `scripts/test-all.sh`, `model/m4_tamper.py`.

### What was found

- **Every case ended as expected.** A changed weight: the commitment (3 cases). The hints as a whole,
  one byte short, one value short, one value long: their count, before any check (3). One changed
  hinted value, in each of the seven kinds of product, the first and the last value, and values
  exchanged: the check of that value's own product, block, head and position (11, and 1 for the
  absorbed change below). A changed prompt or reply token with the old hints: product 1 of block 0 at
  the token's position (5). The same with hints made again by the witness: the top-token rule (4).
- **A wrong hint that nothing but the check can notice.** One hinted value, changed by one, is rounded
  away by the requantisation after it: the operands of every product, the residual stream after the
  embedding and after every half block, and every logit are what they were with the honest hints
  (`downstream`; a test asserts the three digests equal on each synthetic model, and the case is found
  by that comparison on GPT-2 124M). A guest that took its products from the hints unchecked would
  compute the same reply. The check of that product rejects it, natively and in the guest.
- **The last reply token.** No position that predicts a reply token reads it. With hints made again
  the top-token rule refuses it, at the last index. With the old hints the check of the last position
  refuses it first; that position is processed although the statement of `SPEC-0001` does not need
  it. Either way it is refused.
- **What the guest does not refuse, shown as a case.** One weight changed, the commitment of the claim
  set to the SHA-256 of the changed file, hints made again: the guest accepts, with the other
  commitment in its public values, in as many cycles as the control. Every requirement of the guest is
  met. It is a claim about another model, and only whoever compares the commitment with the published
  one can refuse it: the verifier of M5 and M6. In the same way a changed prompt to which the model
  gives the same reply is a true claim: two of the three synthetic models write one token whatever
  they read, and for them the case with a changed prompt and hints made again must be accepted, and
  is.
- **Two requirements of the guest cannot be reached by any input.** Hints left over after the forward
  pass, and a product asked for out of order: the number of hints is required first, and the forward
  pass of a request takes exactly that many. They are tested natively by driving the check directly
  (`crates/check/tests/synthetic.rs`, since M3). `SPEC-0002`, section 8, says so now.
- **The sweep.** Natively, every hinted value of one request on each of the three synthetic models,
  changed in four ways (plus one, minus one, one bit flipped, another 32-bit word from a seeded
  generator): 44,116 changed sets of hints, each rejected by the check of the changed value's own
  place, none otherwise (measured; the total derived). A build with overflow checks runs a part of the
  same sweep and no arithmetic of the forward pass overflowed on the changed values, which include
  arbitrary 32-bit words. On GPT-2 124M, natively, two values of each kind of product: 56 changed
  sets, each rejected. Through the guest: 96 changed values on each synthetic model. The seed is
  20261122, in the code and in the output. The native check and the guest are one crate compiled
  twice; the native sweep is not a run of the guest.
- **SP1's executor reports the exit code of a guest only with gas estimation on.** With it off, the
  report holds exit code 0 whatever the guest did: the executor that fills the exit code in is the one
  that estimates gas (read in the source; measured: the same wrong hint gives 1 with gas estimation on
  and 0 with it off, `crates/sp1/tests/tamper.rs`). The build plan suggested running the
  tamper cases without gas estimation to save memory; they run with it on for this reason. One earlier
  record is touched: the run of M2 without gas estimation printed `guest: exit code 0`
  (`research/runs/M2-exit-test.md`, section 4). That zero said nothing; the comparison of the public
  values in the same output is what showed the run was accepted. A note there says so, the command no
  longer prints an exit code for such a run, and the block is recorded again
  (`research/runs/M4-exit-test.md`, section 5).
- **Exit codes, read and not decided.** Every requirement of the guest fails with a panic, exit
  code 1. The one way this guest ends with SP1's code for a prover's bad input, 3, is SP1's own halt
  when the claim says mode checked and there are no hints to read (measured). SP1's source says of
  that code: "Patches should call this on any hint check that would otherwise panic, so a malicious
  prover cannot forge a "panicked" proof by feeding wrong hints." (`crates/zkvm/lib/src/lib.rs`,
  lines 28 to 30, at `d83ed91`). What follows for M5 and M6 is written in
  `research/evidence/sp1-findings.md`, section H11: a verifier must accept exit code 0 and nothing
  else, which SP1's does unless asked otherwise and built with a feature called `experimental`; a run
  of this guest that stopped has committed nothing and names no claim, whatever its exit code; so the
  choice between 1 and 3 changes nothing for such a verifier. The guest was not changed.

### The test suite

`scripts/test-all.sh` has thirteen steps now; `--quick` runs the tamper tests on the synthetic models and skips the
last five steps. The exit test, as the first run in a fresh clone, took 814.34 s, of which the command that runs the
29 cases in the guest is 670.36 s, with a peak memory footprint of 5.57 GB (measured, one run;
`research/runs/M4-exit-test.md`, section 2; the GB derived). In a second fresh clone (section 4; measured, one run
each): the quick tests take 189.74 s as the first run and 45.43 s once built, where they took 16.06 s at M3; the
whole suite 1294.56 s once built, of which the M0 exit test printed 37 s for itself, the M1 exit test 120 s, the M2
exit test 270 s, the M3 exit test 65 s and the M4 exit test 755 s. Each of the 29 cases had the same outcome,
cycles and prover gas in both clones.

### Corrections carried over from the verification of M3

Ten small items. No recorded output was edited; where a correction changed a line that a script prints, the block
was recorded again (`research/runs/M4-exit-test.md`, section 5) and a note added to the older transcript.

1. Design 2 for Llama 3.1 8B, 2 x 10^5 to 3 x 10^5, is now said to be at the fastest published prover rate, which
   its vendor reports of its own system (asserted), beside the range at SP1's published rate, 9 x 10^5 to
   1.5 x 10^6 (projected; both lines of `python3 -I model/designs.py`).
2. Rates graded derived from measured cycles where a sentence called them measured (among them the 19.08 cycles
   per nonlinear value).
3. `docs/02-designs.md` says beside its tables of GPU time per zkVM that this is not a benchmark of those zkVMs,
   none of which was run to produce it.
4. `docs/02-designs.md`, `docs/04-zkvm-choice.md` and `model/m3_checked.py` stated as fact that a cycle of mode
   checked costs more gas because more of its instructions are multiplications and SHA-256 rows. The split of the
   gas was never measured. They now give 0.983 PGU per cycle for the rest of the short checked run with its three
   hashes taken out at the M0 rate (projected), and call the cause an explanation that was not measured.
5. The estimate of 1.3 x 10^10 to 2.6 x 10^10 cycles for design 2 is labelled as the estimate before M3, with the
   measured 22,108,731,834 beside it.
6. `plan/ARCHITECTURE.md` said that a false claim passes one check with probability about 2^-122, and that hashing
   the hints before deriving challenges is necessary for soundness; both are now working assumptions of a Draft.
7. The first entry on M3 in this log has a note that its item "Recorded as at M2" describes the first recording.
8. Section H10 said that the guest's code crosses one boundary of 2^16 bytes without recorded output.
   `python3 -I model/guest_loops.py --sections` now prints the section table and the count, recorded: the
   read-only data lies before the code, and one multiple of 2^16 lies inside the code (measured; count derived).
9. `docs/FAQ.md` said each of three reasons to stop has a stop rule; the plan has none for the security argument.
10. A comment in `spike/m0/field/src/lib.rs`, line 5, was reworded with the same number of lines, and every
    `RESULT` line of the M0 exit test, without its times, is still a line of `research/runs/M0-exit-test.md`.

Nothing was installed. New: `crates/host/src/tamper.rs`, `crates/sp1/src/tamper.rs` and their tests,
`scripts/m4-exit-test.sh`, `model/m4_tamper.py`, the transcript, section H11 of the SP1 findings, pending decision
P-9 (which exit code a failed check ends with) and sections 4.4, 8, 13 and 14 of SPEC-0002 (still Draft).
`model/designs.py` was not changed: this milestone measures none of its guesses.

### Not done, and limits

- Nothing was proved. Whether a proof of a tampered run can be made, and that a verifier rejects it, is M5; what
  is said here about proofs and verifiers was read in SP1's source, not run.
- No security argument. The changes tried are small steps and values from a seeded generator that knows nothing
  of the challenges. A tamper test cannot show that no wrong value passes.
- One request on GPT-2 124M, of 16 + 16 tokens; the request of 512 + 512 tokens was not tampered with. One change
  per case, apart from the claim about another model.
- The claims the guest refuses before it reads a hint (another semantics identifier, bytes that are not a claim, a
  token id outside the vocabulary, too many positions, a weights file that is not valid) are tested with their
  messages on a synthetic model, not on GPT-2 124M.
- The guest's message for the top-token rule does not say which reply token failed; the native run does.
- One machine, one operating system. The messages of a panic are read as SP1 6.10.0 and its Rust toolchain write
  them; another release may write them otherwise, and the tests would then fail rather than pass by mistake.
- The time this milestone took was not measured.

### Questions of direction

1. **P-9: which exit code should a failed check end with?** What was read is in section H11 of the SP1
   findings. For a verifier that accepts only exit code 0 the choice changes nothing; it changes the
   guest program. If it is to change, it should change together with whatever P-8 decides, before the
   program identity is fixed for M5, so that the runs of M3 are recorded again once.
2. **Should the public values say more?** The guest commits the claim it was given, and the verifier
   must compare the commitment with the published one. Whether the published commitment, or the
   identity of the request, should be bound in another way is a question about `SPEC-0001`, not about
   the guest.
3. **Is the position of the last reply token to stay in the guest's forward pass?** The statement does
   not need it; the estimates count it. With it, a changed last reply token is caught twice.

### Next

Milestone M5, the first real proof (`plan/BUILD-PLAN.md`). Before any GPU is rented: the choice of card
against section 2.8 of NVIDIA's driver licence (the stop rule of M5). Before the program identity is fixed:
P-8 and P-9.

## 22 Nov 2026: milestone M4, summary sentences of the tamper tests reworded after its verification

**What was wrong.** A check of the record of M4 from clean checkouts found summary sentences that give the result
of the tamper tests as a rule about the guest ("a changed weight, prompt token, reply token or hint makes it stop,
for the reason it should"). The record holds something narrower: 27 changed inputs on GPT-2 124M, each refused for
the expected reason (measured; `research/runs/M4-exit-test.md`, section 2). One sentence, in
`plan/ARCHITECTURE.md`, said that each of the guest's requirements stops it on GPT-2 124M. The cases there reach the
commitment, the two requirements on the count of the hints, the check at the places the cases name, and the
top-token rule; not that the first input is a claim, that it names the semantics `intgpt2-v1`, that the file is a
valid weights file, or that token ids and the number of positions are ones the model accepts. Those are tested on
a synthetic model, each with its message (`every_refusal_of_a_claim_says_why` in `crates/sp1/tests/tamper.rs`).

**Corrected.** The sentences, in `README.md`, `docs/README.md`, `docs/02-designs.md`, `docs/05-open-questions.md`,
`docs/FAQ.md` and `plan/ARCHITECTURE.md`, now say what was run: in each of the 27 cases tried the guest stopped
for the reason the change implies, which shows nothing about changes that were not tried. A list in
`plan/ARCHITECTURE.md` said of a changed hinted value that the check of its place fails "and no other"; the guest
stops at the first check that fails, so it now says that the check which failed was the one of that place. Nothing
was run again and no figure changed: the count of 27 and the counts by kind, 3, 3, 6 and 15, are those that
`python3 -I model/m4_tamper.py` prints from the record ("expected to be refused: 27"; "weight 3, hint 15, prompt 3,
reply 6"). The tracked documents were searched by hand for "stops", "makes it stop", "makes the guest fail", "for
the reason it should", "says why" and "says which"; tables of results with their counts, and the clauses of the
exit test as the plan words them, were left as they are.

## 22 Nov 2026: milestone M5, part A: the first proof of a synthetic model, the verifier, the scripts for the GPU machine

Part A of M5 is everything that can be done before a GPU is rented: on one laptop. **Passed, as
part A is worded in the transcript.** The exit test of M5 in `plan/BUILD-PLAN.md` is completed by part B, a
proof of the request of 16 + 16 tokens of GPT-2 124M on a rented GPU machine, which is not started.
Transcript: `research/runs/M5-exit-test.md`, part A. Derived figures: `python3 -I model/m5_proof.py`.

**What was proved is a run on a synthetic model with random weights, with SP1's CPU prover. It says nothing
about GPT-2 and does not predict a GPU. No security claim is made.**

### What was found

1. **A real proof.** The checked guest, the program of the record of M3, on `synth-c` with 4 + 5 tokens:
   597,503 cycles and 769,888 PGU in the executor, the fewest of the three synthetic models for that request
   (`synth-a` 2,114,243 cycles, `synth-b` 2,748,708). Compressed: 37.281 s of proving, 46.84 s for the whole
   command, 7,354,384,384 bytes of peak resident memory, a peak memory footprint of 13,704,362,192 bytes,
   a proof file of 1,272,695 bytes. Core, for comparison: 14.775 s, 2,802,413 bytes. All measured, one run
   each, with one SP1 worker of each kind. The first settings tried were enough.
2. **The verifier accepts it** in 0.03 s: key of the recorded program, exit code 0, public values bound by
   the proof, SP1's verifier, and the public values exactly the claim followed by the digest of the logits,
   which is reported and not required. It needs SP1's crate `sp1-verifier` and no SDK, and compiled in
   20.21 s (measured).
3. **The verifier refuses what was tried**, each for the expected reason: 14 cases at the command line (the
   claim's mode, commitment, semantics identifier, a prompt token and a reply token changed; changed public
   values; a changed proof and two truncated ones; another program; a run that stopped with exit code 1; a
   core proof; a mock; a caller who contradicts the request), and as tests with sweeps over the honest
   proof: 16 changed claims, 129 changed public values, 440 places with one bit changed, 27 truncated or
   extended files, the 187 values of the statement inside the proof, and 100 other encodings, of which those
   that read as the same proof are refused for their encoding (measured). [Corrected on 23 Nov 2026, the two
   entries of that day. "Each for the expected reason" holds for the 14 cases, the 16 claims, the 129 public
   values and the 27 files. 8 of the 187 places are a digest that is made again: nothing changes there, and
   at every other place the changed file was refused. Of the 440 one-bit changes, of 138 of the 187 places
   and of the encodings that do not read as the same proof, the tests require a refusal and not a reason.]
   Forged files that need no prover are refused too. These are statements about what was tried.
4. **A run that stopped can be proved**, which M4 could only read: with one changed hint, 127,449 cycles and
   exit code 1. SP1's client refuses the proof, SP1's verifier crate refuses it because the feature
   `experimental` is off, and `intgpt2-verify` refuses it with the reason `exit-code` (measured).
5. **The program has an identity**: the hash of its verifying key, in `crates/verifier/program.txt`, printed
   by a command and held to the guest by a test.
6. **The stop rule of M5 did not fire.** The check it asks for is recorded: an NVIDIA L40S is a data-centre
   card in NVIDIA's own table, and section 2.8 of the driver licence names GeForce and Titan and is read as not
   reaching it. Not legal advice (`research/evidence/sp1-findings.md`, section H13, with what was not
   established).
7. **Read about the GPU machine, not run** (section H12): SP1's executor on x86-64 Linux keeps the guest's
   memory and a ring of about 1.43 GiB (SP1's comment) in `/dev/shm`, so the container must be started with
   a large one; the client fetches the GPU server without checking it and gives it one second to open its
   socket (the scripts fetch it first and check it, and start one beforehand if the first try fails); the
   released server was built with CUDA 12.8.1, needs `libcudart.so.12` and glibc 2.34, and holds
   the string of the L40S's compute capability, `sm_89`.

### What was built

- `crates/sp1`: the commands `prove`, `prove-elf` and `vkey` (`src/prove.rs`), the feature `cuda`, their tests.
  `crates/verifier`: the library, the command `intgpt2-verify`, `program.txt`, tests without and with real proofs.
  The guest program did not change. `scripts/m5-exit-test.sh`, `m5-guard.sh`, `m5-bundle.sh`, `m5-gpu-setup.sh`,
  `m5-gpu-run.sh`; `model/m5_proof.py`; `tests/m5/`, on made-up input that says so.
- The bundle was made, unpacked and built here, the CUDA prover compiled (it cannot run on this machine), the
  set-up script's decisions were tried on made-up `nvidia-smi` output, and the run script was run in full with the
  CPU prover and a stand-in for `nvidia-smi`.
- Installed: one crate in cargo's cache, `sp1-cuda` 6.10.0 (196K as `du` prints it). Downloaded into ignored
  folders and not run: SP1's GPU server archive, `rustup-init` 1.29.0 for Linux, NVIDIA's CUDA runtime package
  12.8.90, and the pages named in section H13.
- Documents: sections H12 and H13 of `research/evidence/sp1-findings.md`, a note below P-8 and P-9 in
  `plan/DECISIONS.md` that part A was built with the working choices, a section of `CLAUDE.md`. Carried over from
  the verification of M4: five places that gave 24,147,804,228 cycles or the ratio 7.41 beside the checked guest of
  M3 now say that these are the plain guest of M2, with the like-for-like 7.40; `model/designs.py` and
  `model/model.py` print two derived figures that only prose had, 5.5 x 10^10 cycles and 1.1 x 10^13 to
  3.5 x 10^13 gas; the explainer's 143,000 instructions per token are labelled illustrative.

### Not done, and limits

- No proof of GPT-2, nothing on a GPU, nothing on Linux; what the scripts for the GPU machine do after their
  decisions was not tried. How the time and memory of SP1's CPU prover grow, and its memory with SP1's default
  numbers of workers, were not recorded. The verifying key was computed on one machine.
- No wrong proof that is meant to pass was attempted. The verifier was not read by a second person. The time this
  part took was not measured.

### Questions of direction

1. **P-8 and P-9 before part B?** Changing either later means a new program, a new key and proofs made again.

## 22 Nov 2026: milestone M5, part A, three corrections after its verification

Independent reviews, made from clean checkouts, rejected the record of part A for three reasons. All three
are about what documents say. No program, script, test or recorded block was changed, no proof was made again,
and no figure changed: `python3 -I model/m5_proof.py` prints the same before and after. Section 8 of
`research/runs/M5-exit-test.md` is new and has what was run for this entry. (`354f6fa` is the last commit
before M5.)

**1. A digest that another checkout does not reproduce.** The output of `prove-elf` in section 2 of the
transcript has the SHA-256 of the file of the M0 guest, the "other program" of the verifier's cases. It
depends on the folder of the checkout, and nothing said so. Built from one commit in two folders, the file has
the same size and differs in the table of symbols only; without it the two files are the same, and their
verifying keys are the same and are the recorded one (measured; transcript, section 8). `spike/m0` is as it
was at M0: it has nothing of what the correction of M3 did for `crates/guest` (section H10 of the SP1 findings,
last paragraph). Corrected: "How to read it" of the transcript, and `crates/README.md`. Not claimed: that the
key is the same on another machine. The program holds names of files under cargo's home, so it may not be.

**2. Where a copy of a source came from.** The transcript said that a copy of a page read for section H13 of
the SP1 findings was saved by hand, and nothing in the record supported that; the words are withdrawn. The text
that was read is what `research/evidence/scripts/htmltext.py` makes of the page's HTML (transcript, section 8);
how the copy was made is not recorded. Sentences that said no figure was collected for another card than the
RTX 5090 said more than the repository can know of work outside it: `docs/02-designs.md`,
`docs/04-zkvm-choice.md`, `docs/05-open-questions.md` (Q18), `plan/ARCHITECTURE.md` and section H1 of the SP1
findings now say that none is recorded here.

**3. Money figures resting on a rental index.** Section H13, `plan/ARCHITECTURE.md` (risk 5) and the checklist
before going public (`plan/PUBLIC-RELEASE-CHECKLIST.md` at commit `eec4ad1`) said that no figure of a rental
provider is in this repository. A rental index stood behind the early money figures, as
`research/evidence/crosscut-findings.md`, section 1.0, says. The three places were corrected. The index and every
figure computed from it were taken out at milestone M11 (`plan/DECISIONS.md`, D-014).

## 23 Nov 2026: milestone M5, part A, two sentences corrected after the second verification

Corrected after a second review, documents only. The bullet of `CLAUDE.md` on the scripts for the GPU machine, added
on this branch, was false; it now says what the scripts do not name and what milestone M5 adds to documents, and
nothing it forbids of the scripts became allowed. Item 3 of the entry of 22 Nov 2026 on part A counted all 187
values of the statement inside the proof as changed and refused, and put the 440 one-bit changes under "for the
expected reason": 8 of the 187 places are the digest itself and change nothing, and the one-bit test requires a
refusal and names no reason (measured, as recorded; the line `REFUSALS changed proof: one bit` of the transcript).
The correction stands in that entry.

## 23 Nov 2026: milestone M5, part A, what the sweeps of the verifier's tests require

Corrected after the second review, documents only; `python3 -I model/m5_proof.py` prints the same. The correction
above first gave a number no script prints; the record has 187 places, of which 8 change nothing (measured).
Besides the one-bit changes, the test requires no reason for 138 places of the statement, all found with the reason
`proof` (measured), nor for the encodings that do not read as the same proof; "How to read it" of the transcript now
says what each test of `crates/verifier/tests/real.rs` requires. `plan/BUILD-PLAN.md`, `plan/ARCHITECTURE.md` and
`docs/FAQ.md` said "each for the expected reason" of all the changed proofs tried; they now say it of the cases at
the command line, for which the exit test requires the reason. A search by hand found no script for the GPU machine
that names the rental provider, and no amount, address, key, account or offer in the lines that M5 adds to
documents.

## 23 Nov 2026: milestone M5, part B: the first proof of GPT-2 124M by this project

**M5 passed.** A compressed proof of the checked guest on GPT-2 124M, the request of 16 + 16 tokens, made with
SP1 6.10.0's CUDA prover on a rented GPU machine, is accepted by `crates/verifier` on the laptop, against the
model commitment that the repository records. Transcript: `research/runs/M5-exit-test.md`, part B. Derived and
projected figures: `python3 -I model/m5_proof.py`.

**No security claim is made.** It is one proof of one request. Nothing follows for the request of 512 + 512
tokens but a projection, and nothing about changes that were not tried.

The proofs were made on 22 Nov 2026 (UTC) on a rented GPU machine; the logs and proof files were copied to the
laptop, where the proofs were verified and the result recorded.

### What was found

1. **The proof.** Compressed, SP1's constant-size kind: 1,272,787 bytes; 1048.124 s of proving, 19.284 s to
   set up the key, 1.227 s to build SP1's client (measured, one proof). It was made at the first attempt. The
   smallest proof before it, the checked guest on `synth-c` with 4 + 5 tokens, took 3.214 s of proving and
   20.088 s for the key, at the first attempt too (measured).
2. **The verifier accepts it** on the GPU machine and on the laptop, which has no GPU and for this needs no
   weights, hints or prover: 0.33 s for the command in its first run, 0.03 s in the next (measured). The key
   computed on the GPU machine is the recorded one (measured).
3. **The verifier refuses each of 10 changed cases for the expected reason** (measured): a claim with another
   mode, model commitment, semantics identifier, prompt token or reply token; changed public values; a proof
   with one bit changed, the first half of one, one without its last byte; a caller who contradicts the
   request. The sweeps of part A were not made on this proof.
4. **Memory**, at a request whose hints are 15,317,056 bytes: at most 27,535 MiB of GPU memory in use over 205
   samples, 24,663,805,952 bytes of peak resident memory for SP1's GPU server and 453,980,160 for the proving
   process (measured; a peak of GPU memory between two samples is not seen; the memory of the processes the
   server starts was not read, so the total of the machine is not known).
5. **The rate** of that proof is 3,110,497 cycles and 4,347,790 PGU per second (derived, from the cycles and
   gas of the same request in SP1's executor at M3). At it, 64 + 64 tokens project to 1,459 s and 512 + 512
   to 7,108 s by cycles and 7,206 s by PGU (projected). Not compared beyond a table of unlike rates: the
   published rates for SP1 are for other cards, other workloads and other releases
   (`docs/05-open-questions.md`, Q4). It answers none of Q4's question.
6. **The GPU was not busy all the time.** `nvidia-smi` gave 0 % in 75 of the 205 samples and 90 % or more in
   32, 36.8 % on average (samples measured, average derived). So the rate is one of the whole machine and
   what limited it was not measured. This is new and bears on M6: a projection of 512 + 512 tokens from it
   says nothing about what the card could do with the rest of the machine faster.
7. **SP1's GPU prover and the scripts behave as read** (`research/evidence/sp1-findings.md`, section H12, note
   at the end): the server of release 6.10.0 started in the time SP1's client gives it, with NVIDIA's CUDA
   runtime package and 131,072,000 KiB of `/dev/shm`; how much of that was used was not measured.

### What was built here

- `scripts/m5-gpu-verify.sh`: verifies on this machine a proof that was copied off a GPU machine, against the
  recorded commitment, and ten changed cases for their expected reasons. `model/m5_proof.py` reads the tables of
  samples of `scripts/m5-gpu-run.sh` and more than one file; tests of both in `tests/m5/`.
- `intgpt2-sp1 prove` with SP1's mock names the mock in the line about its file (it said "a compressed proof").
  Host side only: the guest program is the one of the record of M3, same file, same `PROGRAM` line.
- The documents were brought up to date. `model/designs.py` was left as it was: it has no place for a measured
  proving rate, and no design figure depends on this one. The README had a note that the bundles of 64 + 64 and
  512 + 512 tokens were not tried; they were, the first for the run on the GPU machine and all three here
  (transcript, section B6).

### Open

1. **P-8 and P-9**, still pending. Changing either now also refuses the proof of GPT-2 124M.
2. **What limits the rate on a GPU machine** (item 6): a question of direction.

## 23 Nov 2026: milestone M5, part B, what the record says of CLAUDE.md, and one sentence of the explainer

Corrected after independent reviews from clean checkouts, which repeated what can be repeated by command and named
two faults, both of words. Documents only; no figure changed.

1. **Part B was marked as passed although one thing it was asked for was open**: that the documents no longer say
   that no proof of GPT-2 exists. `CLAUDE.md` still said it in two places (corrected later the same day: the entry
   "`CLAUDE.md` corrected" below). The result of part B in `research/runs/M5-exit-test.md` now says that (1) to (3)
   of its exit test are met and (4) is open in that one file, and so do `plan/BUILD-PLAN.md`, the repository map of
   `README.md` and a line of the checklist before going public (`plan/PUBLIC-RELEASE-CHECKLIST.md` at commit
   `eec4ad1`). Where the words stood, at the state this entry was committed with:

   ```
   $ git grep -c -i -E 'no (proof of GPT-2|GPT-2 proof)|is to prove the request' -- ':!research/log.md'
   CLAUDE.md:2
   docs/05-open-questions.md:1
   plan/PUBLIC-RELEASE-CHECKLIST.md:1
   research/runs/M5-exit-test.md:3
   ```

   Only the two lines of `CLAUDE.md` were wrong; the others speak of part A or of this point.
2. **`docs/explainer.html` said that no figure on the page was measured on a GPU.** Two points on its cost ladder
   are marked as measured by the inference-proofs benchmark, one of them on Llama 4 Maverick, and the page also
   leans on prover speeds that others measured. The sentence now says "by this project", speaks of the design
   figures only, and says whose the two points are.

## 23 Nov 2026: milestone M5, part B, the proof of 64 + 64 tokens

A second independent review of part B named one fault of the record.

**The documents said that one request of GPT-2 had been proved, and there were two.** A second run was made on the
rented GPU on 22 Nov 2026 (UTC), after the one that is recorded: the smallest proof again, and the request of 64 +
64 tokens. Its files were copied off after the first ones and the record did not have them. They are recorded now:
`research/runs/M5-exit-test.md`, section B9, at commit `3a639ff`, with the log and the tables of samples whole. The
exit test of M5 does not ask for that proof; nothing that was recorded before changed.

- **The proof**: compressed, 1,273,171 bytes; 1441.584 s of proving, 20.610 s to set up the key, at the first
  attempt; at most 27,407 MiB of GPU memory in use over 281 samples; peak resident memory 25,245,364,224 bytes for
  SP1's GPU server and 553,431,040 for the proving process (measured, one run).
- **Verified on the laptop** against the recorded model commitment and a request made there from the weights file:
  accepted, and refused in each of the same 10 changed cases for the expected reason (measured). The digest of the
  logits in its public values is the one the guest gave for that request in SP1's executor at M3.
- **The rate**: 3,147,125 cycles and 4,401,521 PGU per second; it took 0.988 times the 1,459 s that the proof of
  16 + 16 tokens projects for it (derived). From it 512 + 512 tokens project to 7,025 s by cycles and 7,118 s by
  PGU, from the first 7,108 s and 7,206 s (projected). Two requests, one run each; what makes the difference was
  not looked into.
- **Times vary from run to run**: the smallest proof took 3.214 s of proving and 20.088 s for the key in the first
  run, 6.171 s and 39.318 s in the second (measured). For GPT-2 this is not known.
- **The GPU was not busy all the time here either**: 0 % in 99 of 281 samples, 90 % or more in 35, 36.5 % on average
  (samples measured, average derived).
- **No security claim is made.** Of GPT-2 there is one proof of each of two short requests, and none of the request
  of 512 + 512 tokens.

Changed beside the record: `model/m5_proof.py` projects from each proved request to the larger ones, where it took
the first proof of the file only (test first, `tests/m5/test_m5_proof.py`; for a file with one such proof the output
is the same as before). No guest, prover or verifier was changed. The documents that spoke of one proof or one
request now speak of two, among them the checklist before going public (`plan/PUBLIC-RELEASE-CHECKLIST.md` at
commit `eec4ad1`), which had also counted two places with token ids that GPT-2 wrote where
`tests/requests/gpt2-512x512.txt` and the transcripts are more. The entries above are as they were written: where
they say "one proof of one request", they speak of the first.

## 23 Nov 2026: milestone M5, part B, `CLAUDE.md` corrected

A fourth review of part B found (4) of part B, "the documents no longer say that no GPT-2 proof exists", still not
met in `CLAUDE.md`, and three smaller sentences elsewhere that spoke of one proof. Corrected the same day, documents
only: `CLAUDE.md` now says what has been proved (a synthetic model on a CPU at part A, GPT-2 124M on 16 + 16 and
64 + 64 tokens at part B, not 512 + 512), that `scripts/m5-gpu-verify.sh` verifies those proofs here and that they
are kept outside git, and that parts A and B were made with the working choices of P-8 and P-9. The result of part
B in `research/runs/M5-exit-test.md` (all four points met), `plan/BUILD-PLAN.md`, `README.md` and the checklist
before going public (`plan/PUBLIC-RELEASE-CHECKLIST.md` at commit `eec4ad1`) follow. `specs/SPEC-0002-checked-matmul.md`,
section 1 (still Draft), `docs/explainer.html` and `docs/FAQ.md` now name the two proofs of part B.

The search, run after the change, finds none of the stale sentences outside this log, which quotes them:

```
$ git grep -nE "No proof of GPT-2 124M exists|is to prove the request|One short request of that model|on a short request, at part B|what it says of proofs is out of date" -- ':!research/log.md'; echo "exit $?"
exit 1
```

### Open

- P-8 and P-9, and what limits the rate on a GPU machine (the entry on part B).

## 23 Nov 2026: milestone M6, the full request of 512 + 512 tokens

**M6 passed.** A compressed proof of the checked guest on GPT-2 124M for the full request of the yardstick,
512 prompt and 512 reply tokens (`tests/requests/gpt2-512x512.txt`), made with SP1 6.10.0's CUDA prover on a
rented GPU machine with one NVIDIA L40S, is accepted by `crates/verifier` on the laptop, against the model
commitment that the repository records, and the same 10 changed cases of it are refused. `docs/01-baseline.md`
and `docs/02-designs.md` have the measured figures, and the README says what was measured. Transcript:
`research/runs/M6-exit-test.md`, recorded at commit `520722f`. Derived figures:
`python3 -I model/m5_proof.py --m6`.

**No security claim is made.** It is one compressed proof of one request, made once, on one machine. No
cost-versus-serving multiple of GPT-2 124M is stated: the time to serve it was not measured.

Decided on 23 Nov 2026 before the proof: P-8 and P-9 were settled as D-009 (weights and hints stay bound by
SHA-256) and D-010 (a failed check stays a panic, exit code 1), keeping what is built (`plan/DECISIONS.md`); the
edits of `CLAUDE.md` that M6 needs were made in commit `43714f5`. The proof was made on 23 Nov 2026 on a rented
GPU machine. The ten files copied off it were checked against the SHA-256 reported from the machine, the proof was
verified on the laptop, the bundle was made again from its commit, and the whole test suite was run in a fresh
clone.

### What was found

1. **The proof.** Compressed: 1,276,755 bytes, of which 4,186 are public values; 6358.076 s of proving,
   17.022 s to set up the key, 0.993 s to build SP1's client, at the first attempt (measured, one proof). The
   smallest proof before it, the checked guest on `synth-c`, took 2.792 s of proving and 17.060 s for the key
   (measured).
2. **The verifier accepts it** on the GPU machine and on the laptop, which needs no GPU, weights, hints or
   prover for it: 0.51 s for the command in its first run, 0.03 s in the next (measured). The digest of the
   logits in its public values is the one the guest gave for this request in SP1's executor at milestone M3.
3. **The verifier refuses each of the 10 changed cases for the expected reason** (measured), as for the two
   short proofs: five changed claims (mode, commitment, semantics identifier, prompt token 0, reply token 511),
   changed public values, one changed bit, two truncated proofs, a caller who contradicts the request.
4. **Faster than projected.** 3,477,268 cycles and 4,927,720 PGU per second of proving; that is 0.895 and 0.882
   times the 7,108 s and 7,206 s that the proof of 16 + 16 tokens projected, and 0.905 and 0.893 times the
   7,025 s and 7,118 s of the proof of 64 + 64 tokens (derived). Proving grew less than in proportion to the
   cycles. One run of each request: how much of that is the request and how much the run is not known.
5. **Memory.** At most 27,249 MiB of GPU memory in use over 1241 samples, less than on the two short requests;
   SP1's GPU server a peak resident memory of 32,282,886,144 bytes, the proving process 2,487,296,000
   (measured; a peak between two samples is not seen; the memory of the processes the server starts, and so of
   the machine, was not read).
6. **The GPU was not busy all the time here either**: 0 % in 317 of 1241 samples, 90 % or more in 228, 45.4 % on
   average (samples measured, average derived). What limited the rate was not measured.
7. **The scripts of M5 worked unchanged**, at the first try: `SET UP`, the program and its key computed there
   the recorded ones, each proof at its first attempt, inside the default cap of 3 hours.
8. **The whole test suite passed** in a fresh clone at commit `520722f`, the exit tests of M0 to M5 (part A)
   included: `ALL TESTS PASSED` in 1838.18 s, with 10,730,455,040 bytes for its largest process (measured;
   transcript, section 8). It needs none of the files of the GPU machine.
9. **The bundle**, made again by `scripts/m5-bundle.sh 512x512` at commit `a385273`, has the size and SHA-256
   that were reported from the run: 915,578,880 bytes, `80571b23...f75f0` (measured here; that this file is the
   one that went to the machine, no log prints).

### Incidents

- The run ended at about 13:04:26Z on 23 Nov 2026 (in the log).
- On the laptop, a first form of the check that the text files of the two proofs are in the log, with
  `grep -F -f`, stopped with `grep: out of memory` on the long line of the public values; an `awk` command did it
  instead (transcript, section 1).

### What was built here, and what changed

- `model/m5_proof.py`: `--m6` reads `research/runs/M6-exit-test.md` with the record of M5 as the starting points of
  the projections, `--bases FILE` does the same for any file, and a new block sets the proof of the full request
  beside what each proof of a smaller request projects for it. Without either option the output is byte for byte
  what section B7 of the M5 record quotes; tests on made-up input hold it to that.
- No program changed: nothing under `crates/guest`, `crates/model`, `crates/claim` or `crates/check`; the `PROGRAM`
  line is the recorded one (transcript, section 6).
- `model/designs.py` was not changed: its GPU times are published rates of other cards applied to measured cycles;
  the rate measured here is of an L40S, so it stands beside them in `docs/01-baseline.md` and `docs/02-designs.md`
  and replaces none.
- The documents were brought up to date with the proof, and P-8 and P-9 are now D-009 and D-010 wherever a current
  statement called them pending (SPEC-0002 still Draft, still no security claim; no integer of SPEC-0003 changed).
  Left as history: the records of M3 to M5, the entries of this log above this one, the printed line "decision P-8
  is pending" of `model/m3_checked.py`, which the record of M3 quotes byte for byte, and the doc comment of
  `crates/check/src/challenge.rs`, which is guest code.

### Open

1. **The serving side of the yardstick for GPT-2 124M.** Measuring it needs a GPU (`plan/ROADMAP.md`).
2. **What limits the proving rate** on such a machine, and **phase 4 of the roadmap**: a larger model, a
   precompile, or stop. Questions of direction.
3. The doc comment of `crates/check/src/challenge.rs` still calls P-8 pending. Correcting it changes the guest
   program, its key and every proof, so it waits for the next change of the guest that is made for another
   reason.

## 24 Nov 2026: the time to serve GPT-2 124M, and the multiple of each proof

**The serving half of the yardstick for GPT-2 124M is measured**, on the model of card of the proofs. The float
GPT-2 124M of OpenAI's release, in bfloat16, was served with vLLM 0.11.0 on 23 Nov 2026 on a rented machine with
one NVIDIA L40S, at full load, three timed runs at each of two levels of concurrency: 4.1684 x 10^-4,
1.4106 x 10^-3 and 3.0962 x 10^-2 GPU-seconds per reply of 16 + 16, 64 + 64 and 512 + 512 tokens (derived from
measured wall times). Over the proving times of M5 and M6 that is a multiple of **2.51 x 10^6, 1.02 x 10^6 and
2.05 x 10^5** (derived). Transcript: `research/runs/serving-time.md`. Derived figures:
`python3 -I model/serving.py`. Not a milestone of the build plan: the item of `plan/ROADMAP.md` that M6 left.

**What the multiple is not.** It is one L40S over one L40S, not the benchmark's H200, and no conversion is
applied. The float model was served and the integer model proved. The proving time is SP1's prover alone,
without generation, which the yardstick counts in. Serving was not tuned: the GPU was at 90 % utilisation or
more in 4 of 1,335 samples taken while a model was loaded (samples measured, count derived), so a busier server would raise every
multiple. One proof of each request.

The files of the run were copied to the laptop. The first attempt stopped before serving anything: pip installed
transformers 5.24.0 with vLLM 0.11.0, which then fails on GPT-2's tokenizer. transformers 4.57.6 was installed in
its place and the run made again; that command is not in any copied file, and the record says so.

### What was built here

- `scripts/serve-gpt2.py`, the same bytes as the `serve.py` that ran, and `scripts/serve-gpt2-gpu.sh`: the set-up,
  the pin of transformers and the run in one file; it was not run as one file, and its header lists what differs
  from the three steps that ran.
- `model/serving.py`: reads the serving lines and samples from the record and the proving times from the records
  of M5 and M6, and prints b, the multiples, the requests served alone, the ratios the documents quote and how busy
  the GPU was; tests in `tests/serving/test_serving.py`. No program changed, and no figure of a proof.
- The documents were brought up to date. Left as history: the records of M5 and M6 and the entries of this log
  above this one, which say that the serving time was not measured.

### Open

- **Whether to serve again with a tuned set-up**, or on the benchmark's card, before the multiple is quoted
  outside this repository (`plan/ROADMAP.md`). Needs a GPU.

## 24 Nov 2026: the plan of milestones M7 and M8, and decision D-011

Milestones M7 and M8 were written into `plan/BUILD-PLAN.md` and decision D-011 into `plan/DECISIONS.md`, on
decisions of that day:

- **Design 3 set aside for now.** The cost of design 2 is cut first, before the precompile is built or the
  benchmark applied to. The estimate, from the shares measured at M3, was that a free inner product would make
  the full request at most 1.73 times cheaper in cycles and about 1.4 times in gas (estimate), at the cost of a
  change to SP1.
- **D-011: the digest of the hints by Poseidon2.** SP1 6.10.0 offers guests a Poseidon2 permutation over its
  field KoalaBear, beside SHA-256 and Keccak. Its source was read on 24 Nov 2026: rows per call in
  `sp1-core-executor-6.10.0/src/air.rs`, cost per row in `src/artifacts/rv64im_costs.json`, and the memory each
  call touches in `src/utils.rs`. On those values a Poseidon2 call costs about 192 units per byte hashed,
  Keccak-256 about 565 and SHA-256 about 1,429 (estimate: arithmetic on read values, without the guest code
  around each call). A first estimate left out the memory term and gave 15 units for Poseidon2 and Keccak as
  dearer than SHA-256; a fact-check of the plan corrected both before it was used. Poseidon2 was chosen; M7
  measures Keccak beside it.
  The model commitment stays SHA-256, so that it can be checked with `sha256sum`; the condition is a measured
  gain of at least 10 % in gas at M7.
- **For M8**, only 16 + 16 and 512 + 512 tokens are to be proved, no 64 + 64.

M7 (a cheaper guest in the executor: Poseidon2, the logits digest, the code outside the products) needs no GPU;
M8 (the M7 program on a rented GPU, with the CPU and the GPU sampled to find what the proving waits for) does.

## 24 Nov 2026: milestone M7, a cheaper guest, measured in the executor

**M7 passed.** The three changes of the plan, each in its own commit and each measured in SP1's executor on
the requests of 16 + 16 and 512 + 512 tokens with the `PROGRAM` line of the guest that ran: the digest of the
hints by SP1's Poseidon2 precompile (decision D-011), the guest's digest of the logits by the same sponge, and
the code outside the products tuned in five steps without changing an integer. On the full request the program
of M7 takes 18,836,985,890 cycles and 21,618,071,690 PGU, 14.80 % and 31.00 % less than the program of M3 that
M5 and M6 proved (measured; shares derived). Transcript: `research/runs/M7-exit-test.md`. Derived figures:
`python3 -I model/m7_guest.py`. Nothing was proved, and no security claim is made.

Nothing was rented for M7. Pull request #10 had been merged without its last commit (`9226942`, the decision on
M8 made in advance), which was carried onto the branch of M7.

### What was found

1. **D-011's condition is met.** Poseidon2 lowered the gas of the full request by 23.54 % against SHA-256 over the
   same hints (derived; the condition was 10 %). Keccak-256, measured over the same hints as the plan asked,
   lowered it by 1.59 % and took 28.70 % more gas than Poseidon2, though 2.85 % fewer cycles (derived).
2. **The digest of the logits by Poseidon2** saved a further 6.20 % of the gas of the full request (derived); the
   loop that turned the logits into bytes went with SHA-256.
3. **The tuning** of the five largest regions outside the products saved 6.03 % of the cycles and 3.79 % of the gas
   of the full request (derived). It stopped by the plan's rule: the fifth step, the arg-max, had been estimated
   at about 1 % and saved 0.32 %, and each region after it would save less.
4. **The integer model did not change.** In every step the native logits keep the SHA-256 of the record of M3
   (`83a80919...1ecb` and `fd1ede60...5c43`), and the guest's digest of its logits is the native one.
5. **Gas and cycles part ways.** Keccak-256 and the tuning saved more cycles than gas, Poseidon2 more gas than
   cycles. Which of the two a proof on a GPU follows (Q4) is milestone M8's to measure.
6. **The verifier of M7 refuses the proofs of M5 and M6** for their program (`REFUSED program`, the key of M3),
   as a new program must (measured on the three GPU proofs; record, section 4).
7. **The exit test passed in a fresh clone**, in a folder of another path length: the same program file, both
   requests with the cycles and gas of the record to the last digit, mode plain, the 29 tamper cases of M4, the
   CPU proof of `synth-c` with the new key, and `scripts/test-all.sh`, `ALL TESTS PASSED` in 2484.95 s
   (measured; record, section 4). Two independent reviews, each in a fresh clone, passed it at `58b4bc1`: one
   reproduced every cycle and gas figure of the exit test and of change 1 to the last digit, the other found
   nothing wrong in the code, the specification, the tests or the documents (record, section 5). Their smaller
   points were taken up in one set of corrections, which changed no program.

### What was built

- `crates/check/src/challenge.rs`: the sponge of the digest and the traits `Sponge` and `ValuesDigest`; tag of the
  seed `intgpt2-check-v2`. `crates/sp1/src/digest.rs`: SP1's permutation natively
  (`sp1_primitives::poseidon2_init`), the vectors `tests/vectors/digests.txt`, and Keccak-256 natively for the
  variant. The guest: the precompile behind `Sponge`, the digest on its standard error, the variant `hints-keccak`
  (off in the recorded program).
- The native commands `check`, `tamper` and `sweep` moved from `intgpt2` to `intgpt2-sp1`, because the top-level
  workspace cannot compute the digest without SP1; the Python oracle reads the digests from the vector file.
- `crates/model`: `prim::attention_row`, `prim::quantise_with_max`, `prim::layer_norm` returning its largest
  magnitude, the queries, keys, values and residual add over slices, and the arg-max keeping its largest entry,
  each with a test that it gives the integers it gave.
- `scripts/m7-runs.sh`, `scripts/m7-keccak.sh`, `scripts/m7-exit-test.sh`, `model/m7_guest.py`. New program:
  202,456 bytes, SHA-256 `c6460347...4a5c`; its key is in `crates/verifier/program.txt`.
- The documents and specifications were brought up to date (SPEC-0002 still Draft, no security claim; the
  commitment of SPEC-0003 stays SHA-256, no integer changed); section H14 of the SP1 findings has what was read.

### Open

- `CLAUDE.md` now says, beside the rule that SHA-256 is called in one module (`crates/check/src/challenge.rs`),
  that the sponge of the digest of the hints is defined in that module and that its permutation is called, as the
  plan of M7 has it, in the guest and in `crates/sp1`. Read as covering every hash of the check, the old sentence
  was a rule that this changes.
- **What comes after M8**, given that the code outside the products is 36.63 % of the cycles of the full request
  in the program of M7 (derived, `python3 -I model/m7_guest.py`): a change of method there, or design 3
  (`plan/ROADMAP.md`, phase 4).

## 24 Nov 2026: milestone M8, the program of M7 on a GPU

**M8 passed.** On a rented GPU machine with one NVIDIA L40S and the same hardware as at M5 and M6, SP1's CUDA
prover made one compressed proof each of the checked guest of M7 on GPT-2 124M: 16 + 16 tokens in 893.255 s of
proving and the full request of 512 + 512 tokens in 4673.533 s (measured). Both were verified on the laptop against
the key of M7, and the ten changed cases were refused for each. Against the proofs of the program of M3 that is
0.852 and 0.735 times the proving time, and the multiples of serving cost became 2.14 x 10^6 and 1.51 x 10^5
(derived). Transcript: `research/runs/M8-exit-test.md`. Derived figures: `python3 -I model/m5_proof.py --m8` and
`python3 -I model/serving.py --proofs research/runs/M8-exit-test.md`. No security claim is made.

The proofs were made on 24 Nov 2026 (UTC), right after M7 passed, as decided in advance (`plan/BUILD-PLAN.md`,
M8). The files were copied to the laptop and checked, the proofs verified there, and the record checked by two
independent reviews.

### What was found

1. **The cheaper guest gave a cheaper proof**, in one proof of each: 0.735 times the proving time on the full
   request, on the same hardware, with 0.690 times the gas and 0.852 times the cycles of the program of M3; on 16 + 16 tokens 0.852
   times, with 0.954 and 0.978 (derived). Gas came closer than cycles in both, and within the program of M7 the
   full request took 1.052 times what the proof of 16 + 16 projects for it by gas and 0.886 times by cycles
   (derived). One proof of each request and program.
2. **The multiple of serving cost of the full request is 1.51 x 10^5**, from 2.05 x 10^5; that of 16 + 16 tokens
   2.14 x 10^6, from 2.51 x 10^6 (derived; one L40S over one L40S).
3. **The GPU still waits about as often**: at 0 % in 24.3 % of the samples of the full request, against 25.5 %
   with the program of M3 (derived). In the seconds before those samples SP1's GPU server had been working on the
   CPUs about as much as before the samples with the GPU busy, 1,168.6 % against 1,226.0 % of one CPU on average,
   and the client was idle (derived). Whether the GPU waited for that work is not established.
4. **The container reached its CPU quota**: a quota of 23.04 CPUs, of which it used 12.45 on average during the
   full request, and it was throttled in 11.2 % of its periods (derived). Whether that lengthened the GPU's idle
   times, the readings, a minute apart, cannot show.
5. **SP1's lines at the level info do not divide the proof**: between `Proving with mode: Compressed` and
   `Destroying key`, 4,668.899 s apart in the full request, SP1 prints nothing, and the GPU server's source is not
   in cargo's registry. What the server does while the GPU is idle is not established.
6. **Memory**: the GPU server's peak resident memory was 32,620,949,504 bytes in the full request, and the GPU's
   memory in use at most 27,313 MiB in its samples (measured).

### Incidents

- Copying the bundle of 931,624,960 bytes from the laptop to the machine took longer than the set-up after it.
- A command that was to end the loop of readings on the machine used `pkill -f`, which matched the command's own
  shell, so it ended before it did anything. It was run again without it. The proof's line `end` is at 03:22:49Z.
- The bundle was made at `da059e4`, then the head of this branch, and not at the head commit of M7's pull request,
  `bf2d846`, as the plan words it: the CPU columns that this exit test asks for are in `scripts/m5-gpu-run.sh`,
  which the bundle carries, and came with `da059e4`. No file under `crates/` differs between the two commits, and
  the machine checked the guest's file and computed its key (record, "What the files do not show").

### What was built here

- `scripts/m5-gpu-run.sh`: three CPU columns in the samples (the machine from `/proc/stat`, SP1's GPU server and the
  proving command from `/proc/PID/stat`) and a line `CPU` per proof. `model/m5_proof.py`: the counts of a proof by
  the program of its key, `--against` and `--m8`, SP1's lines with the seconds between them, and the container's
  throttling. `model/serving.py --proofs`: the multiples of the proofs of a given record. Tests on made-up input
  that says so; the outputs that the records of M5 and M6 quote do not change.

### Not done

- Nothing was tried to make the GPU wait less: not part of M8.
- The proof of 64 + 64 tokens was not made again; the plan has no 64 + 64 for M8.
- The whole suite was not run for the record; the quick suite and the exit test of part A of M5 were (record,
  section 10).

## 24 Nov 2026: the README made a short overview; its tables moved to RESULTS.md and BUILDING.md

`README.md` became a short overview for a reader new to the project: why it exists, the idea, what was achieved,
how the pieces would fit in a data centre, and what is still pending. Nothing was measured or derived for it; every
figure it quotes is one of the records or of a script under `model/`, with its grade. Its long sections were moved
unchanged: the status paragraph, "What is known so far" and "What has been run" to `RESULTS.md`; the repository
map, "Set up", "Run the tests" and "Reproduce the numbers" to `BUILDING.md`. Records written before this entry that
cite those sections of `README.md` mean them in their new files. The section on a data centre describes how the
built prover and verifier would be used; the queue, the delivery of proofs and serving the integer model are not
built, and it says so.

## 24 Nov 2026: what design 1 would take to prove the full request, projected

What would the first idea, design 1 (the forward pass as ordinary code, no check), cost against what is proved
now? `model/serving.py --design1` projects it from the records, nothing typed in: the 8.599 x 10^11
cycles that `model/m2_guest.py` projects for the full request from the run of M2, its prover gas at the 0.9548 PGU
per cycle of that run, and the cycles and gas per second of proving of the two proofs of the full request (M6,
program of M3; M8, program of M7). Result: 166,619 to 247,300 s of proving on one L40S, 46.3 to 68.7 hours, a
multiple of serving cost of 5.38 x 10^6 to 7.99 x 10^6, so 35.7 to 52.9 times the proving time of M8 (all
projected). It assumes that design 1 proves at design 2's rate per cycle or per unit of gas, which was not tried.
Added to `docs/02-designs.md` ("Design 1 on the same card"), `RESULTS.md` (serving section), the README (the
table "From the first idea to today"), `BUILDING.md` and `CLAUDE.md`; a test in `tests/serving/test_serving.py`.

## 24 Nov 2026: after M8, the program of M7 on 64 + 64 tokens

**The request of 64 + 64 tokens was proved with the program of M7**, at the first try, on a rented GPU machine of
the same kind as at M8, in 1204.220 s of proving (measured): 0.835 times the 1441.584 s of the proof of the program
of M3 at M5, with 0.935 times its cycles and 0.863 times its gas (derived). The proof was verified on the laptop
against the key of M7, and the ten changed cases were refused. The multiple of serving cost became 8.54 x 10^5, from
1.02 x 10^6 (derived; one L40S over one L40S). Transcript: `research/runs/M8-64x64.md`. Derived figures: `python3 -I
model/m5_proof.py research/runs/M8-64x64.md --against research/runs/M5-exit-test.md` and `python3 -I
model/serving.py --proofs research/runs/M8-64x64.md`. No security claim is made.

The proof was made on 24 Nov 2026 (UTC), after M8 was merged, on a decision of the same day; the plan of M7 and M8
had left out 64 + 64 tokens. The request was measured in SP1's executor first. The files were copied to the laptop
and checked, the proof verified there, and the record checked by two independent reviews.

### What was found

1. **In SP1's executor the program of M7 takes 4,240,827,121 cycles and 5,478,469,436 PGU on this request**
   (measured; `scripts/m7-runs.sh 64x64`), 0.935 and 0.863 times the program of M3 (derived), and its native logits
   are bit for bit those of the record of M3.
2. **The proof took 0.835 times the proving time of the program of M3**, a larger fall than that of the cycles or
   of the gas, as on 16 + 16 tokens at M8 and unlike the full request, whose fall lies between the two. With the
   proofs of M8, the program of M7 took 0.852, 0.835 and 0.735 times the proving time of the program of M3 on
   16 + 16, 64 + 64 and 512 + 512 tokens (derived). One proof of each request and program.
3. **The proof of 16 + 16 tokens of M8 projects 1,126 s for this request by gas and 1,188 s by cycles** (projected;
   `python3 -I model/m5_proof.py --m8`, which prints that line since this record exists); it took 1204.220 s.
4. **The GPU waited more often**: at 0 % in 38.4 % of the samples, against 35.2 % with the program of M3 (derived).
   In the seconds before those samples SP1's GPU server had used 1,071.0 % of one CPU on average, against 1,285.9 %
   before the samples with the GPU at 90 % or more, and the client was idle; the container used 12.08 of its 23.04
   CPUs on average and was throttled in 13.2 % of its periods (derived). What the GPU waited for is not
   established.
5. **Memory**: the GPU server's peak resident memory was 25,004,797,952 bytes, and the GPU's memory in use at most
   27,279 MiB in the samples (measured).

### What was built here

- `tests/requests/gpt2-64x64.txt`, the request that milestone M5 proved, now tracked; `scripts/m7-runs.sh` accepts
  `64x64`. The bundle was 198,604,800 bytes.
- `model/m5_proof.py` takes the cycles and the gas of the program of M7 on 64 + 64 tokens from section 3 of this
  record; a test holds section 8 of the record of M8 to what `--m8` prints, which has one more line since, the
  projection of 64 + 64 tokens from the proof of 16 + 16 (a note there says so). `RESULTS.md` and `README.md` have
  the proof.

### Not done

- Nothing was tried to make the GPU wait less.
- The whole suite was not run for the record; the quick suite was (record, section 11).

## 25 Nov 2026: the plan of milestone M9, feed the GPU

Planned on decisions of 24 and 25 Nov 2026: after M8 the three things to try are, in this order, a better
machine, the GPU's fully idle time (0 % in 24.3 % of the samples of the full request at M8) and its average
utilisation (46.4 %). The bounds, derived from those samples: at most
1.32 times faster if only the fully idle time went, at most 2.16 times if the GPU were busy all the time. M9 first
reads SP1's GPU server in its source, which is in SP1's repository under `sp1-gpu/` and not, as `CLAUDE.md` says,
nowhere to be read; then proves 16 + 16 tokens under several configurations of machine, CPU count and settings,
and the full request once with the best. It changes no program. Plan: `plan/BUILD-PLAN.md`, "Milestone M9".

## 25 Nov 2026: milestone M9, feed the GPU

**M9 passed.** SP1's GPU server was read in its source at release commit `d83ed91`
(`research/evidence/sp1-findings.md`, section H15), and the program of M7 was proved under the plan's configurations on
two rented machines with one NVIDIA L40S each, on 24 Nov 2026 (UTC): on machine 1 (a Xeon Gold 6438M host, a container
of 40.96 CPUs) 16 + 16 tokens with SP1's defaults in 510.109 s, with half and a quarter of the CPUs in 544.724 s and
680.151 s, with two settings that take work off the CPUs in 498.207 s, and with those and eight core workers in
**426.886 s**; on machine 2, the kind of machine of M8, with SP1's defaults in 960.820 s. The full request of 512 + 512
tokens, proved once on machine 1 with the configuration of the fastest run, took **2484.701 s**, 0.532 times the
4673.533 s of M8, and its multiple of serving cost became 8.02 x 10^4, from 1.51 x 10^5 (derived; one L40S over one L40S). Every proof was
verified on the laptop against the key of M7, with the ten changed cases refused for each proof of GPT-2 124M.
Transcript: `research/runs/M9-exit-test.md`. Derived figures: `python3 -I model/m5_proof.py --m9`, `python3 -I
model/m5_proof.py --permits` on the files of the machines, and `python3 -I model/serving.py --proofs
research/runs/M9-exit-test.md`. One proof of each configuration. No security claim is made.

As decided in advance (`plan/BUILD-PLAN.md`, M9), the server was read, the scripts written with their tests, and
`scripts/m9-gpu-runs.sh` run on each of the two machines. The files were copied to the laptop and checked, the
proofs verified there, and the record checked by two independent reviews.

### What was found

1. **The GPU waited for the CPU side of SP1's pipeline.** The server has one permit for the card; with SP1's defaults
   most samples with the GPU at 0 % came while no proof held it (9 of 17 on machine 1, 58 of 73 on machine 2), and
   fewer CPUs left it free longer (70.1 s, 103.3 s and 204.7 s with every CPU, 20 and 10 on machine 1) while the time it
   was held was 439.6 s, 441.0 s and 474.8 s (section 5 of the record; times measured, sums derived; one proof each).
2. **Eight core workers kept the permit busy**: 7.28 core shards in flight on average against about 3.5 with four, the
   permit free for 5.1 s of 426.3 s, and the proof 0.837 times that of R1 (one proof each). In the full request with that
   configuration the permit was held 99.5 % of the proving.
3. **The machine of M8 was slower on both sides of the permit**: per shard, 3.604 s from the start of its record to the
   core permit (1.879 s on machine 1) and 0.517 s holding it (0.444 s); its container was throttled in 12.5 % of its
   periods. The
   machines differ in their CPUs, quota, kernel, driver and the ECC of the card; which of these made the difference is
   not established.
4. **The two settings that take work off the CPUs** (`SP1_WORKER_VERIFY_INTERMEDIATES=false`,
   `SP1_WORKER_USE_FIXED_PK=true`) gave 0.977 times R1, one proof each; no configuration was run twice, so a difference
   of this size is not attributed to them, and their part in R5 is not separated.

### Incidents

- The laptop's stable Rust toolchain became 1.100.0, from 1.99.0: `rustc` was run inside the clone of SP1, whose
  `rust-toolchain.toml` names the channel `stable`, and rustup updated it. The repository needs Rust 1.91.1 or newer
  and pins none; the machines kept 1.99.0 (`scripts/m5-gpu-setup.sh`). Nothing in the clone was built.
- The files of each run were copied to the laptop while the next ran, the outputs of the proofs compressed with `xz`
  on the machine first.
- `model/m5_proof.py --permits` was run once on machine 2, at the lowest priority, on the partial output of its proof
  while it was being made, to look at the permit's times; nothing from it is used.

### What was built here

- `scripts/m5-gpu-run.sh`: `--label`, `--env NAME=VALUE`, `--cpus N`, `--skip-smallest`; the container's CPU time and
  throttling and the time in each sample; the lines `RUN`, `AFFINITY`, `SERVER-ENV` and `CONTAINER`; the lines at level
  debug kept out of the log. `scripts/m9-gpu-runs.sh`: the runs of M9 one after another, the hints of the full request
  made on the machine and held to the record of M7, the plan's rule for the full request and its stop rules. Tests in
  `tests/m5/test_scripts.py`.
- `model/m5_proof.py`: the table of every proof with the configuration of its run, `--beside`, `--m9` and `--permits`;
  `model/serving.py --proofs` takes a record with several proofs of one request. Tests on made-up files that say so.
- `research/evidence/sp1-findings.md`, section H15; `CLAUDE.md` corrected where it said the server's source could not be
  read (its own commit).

### Not done

- The patch that H15 suggests (taking the permit only once a shard's traces are ready) is written down, not made: no
  change to SP1.
- Machine 2 made R1 only, as the plan asks; the settings of R4 and R5 were not tried on it.
- The whole suite was not run for the record; the quick suite was (record, section 11).

## 26 Nov 2026: milestones M10 and M11 planned

On decisions of that day (`plan/DECISIONS.md`, D-012 to D-015):

- Before going public, a second architecture: SmolLM2-135M of the Llama family (proposed; its facts asserted and
  to be checked at part A), proved with the same SP1, check and verifier code as GPT-2 124M, GPT-2's program and
  key unchanged (`plan/BUILD-PLAN.md`, "Milestone M10").
- Then going public: the whole repository reviewed again, the README by four stages with their
  results and animated figures, a roadmap, guides for integrators, builders and model authors, licence MIT OR
  Apache-2.0, no rental provider named and no dollar figure from a rental ("Milestone M11").

## 26 Nov 2026: the model of M10 is Gemma 3 270M

Gemma 3 270M (`google/gemma-3-270m`) was chosen for milestone M10, for visibility, over SmolLM2-135M, which the
plan first proposed (a plan for Llama 3.2 1B, pull request #19, was closed unmerged). Its design differs from GPT-2's
more than a Llama model's would: sliding-window attention in five layers of six, one key-value head, four RMSNorms per
layer and on queries and keys, two rotary bases, GeGLU, a vocabulary of 262,144 (all asserted, to be read from its
files at part A). Its terms of use are gated on Hugging Face: they are to be accepted, and the laptop logged in,
before part A. The stop rule on cycles is now four times GPT-2's program of M7 (`plan/BUILD-PLAN.md`, "Milestone
M10"; `plan/DECISIONS.md`, D-015).

## 26 Nov 2026: milestone M10, a second architecture: Gemma 3 270M proved by the same prover

Record: `research/runs/M10-exit-test.md`. The exit test of M10 is met: Gemma 3 270M, as an integer model run by a second
guest program, was proved on 16 + 16 tokens and on the full request of 512 + 512 tokens with the same SP1, the same
`crates/check` and the same verifier code as GPT-2 124M, each proof verified on the laptop; its serving time was
measured on the machine of the proofs. The proofs were made on 26 Nov 2026 (UTC); their files reached the laptop that
night and the next morning, in three parts.

### What was found

1. **The model as integers.** Gemma 3 270M fits the scheme of SPEC-0003 with four additions (`specs/SPEC-0004-integer-gemma3.md`):
   a wider residual stream (the float model's reaches 104,162 on the calibration text, measured), RMSNorm by an integer
   square root, rotation tables stored in the weights file, and a window in the local blocks. Its matrix products are
   the same seven kinds, so the three checks of SPEC-0002 check them unchanged. Fidelity 1,015 of 1,059 positions,
   95.85 %, at the first attempt (measured; derived).
2. **The claim under test.** Nothing in SP1, in the claim, in the verifier's code or in any existing line of
   `crates/check` changed, and GPT-2's program is the same file. But `crates/check` had the first model's sizes built
   into how it counts hints and sizes its checks; it gained two generic functions that take them from the model
   (154 lines added in three files, derived). "A new model is a new program, not a new prover" holds for the prover and
   the verifier, and for the check only with that addition.
3. **Keeping GPT-2's program the same file was the hard part.** The second model's code inside `crates/model` changed
   the first guest's file, and so did a function in `crates/check` that was not generic, and a second `impl` block
   there: the compiler's symbol names moved, not the instructions. Hence a crate of its own for the second model and
   generic, appended additions.
4. **Cycles.** The checked guest takes 2.160 times GPT-2's cycles on 16 + 16 tokens and 1.616 times on 512 + 512
   (measured; derived). On the short request 87.8 % of the cycles are spent once whatever the request's length (hashing
   and loading the weights, the passes over the matrices), and the output head with 262,144 logits is 50.9 % (derived).
5. **Proving.** On one rented L40S with the settings of M9's run R5: 1,387.265 s for 16 + 16 tokens and 5,254.337 s for
   the full request (measured, one proof each), 3.250 and 2.115 times GPT-2's at M9 on another machine (derived). The
   proof of 16 + 16 tokens projected the full request at 5,673 s by prover gas; it took 0.926 times that (derived).
6. **Prover gas did not predict the proving time across the two programs.** For 2.169 and 1.784 times the gas the
   proofs took 3.250 and 2.115 times as long, with 3.153 and 1.933 times the shards and a time per shard close to
   GPT-2's (the medians are in the record's table).
   SP1 ends a shard by its trace area and charges 502 elements for each word of memory a shard touches for the first
   time (`research/evidence/sp1-findings.md`, section H16, asserted from its source). The check's pass over a weight
   matrix goes column by column; over the head matrix of 262,144 rows every step touches three words new to the shard,
   and the lengths of the shards give 3.04 and 3.15 such words a step (derived). Not established: that the prebuilt
   server runs the code that was read; what a pass row by row would cost.
7. **Serving and the multiple.** vLLM 0.11.0 serves the full request at 4.3907 x 10^-2 GPU-seconds a reply on the
   machine of the proofs, 1.418 times GPT-2's on its machine; proving costs **1.20 x 10^5** times that, beside GPT-2's
   8.02 x 10^4 (derived). Another model, another program, other machines: not a comparison of one thing changed.
8. **The model's files.** Google's repository hands them out behind a form that was not approved in time. By a
   decision of 26 Nov 2026 they came from a copy without a form and were held to the hashes that Hugging Face publishes for
   Google's repository (`research/evidence/gemma3-findings.md`). `scripts/m10-setup.sh` does that anonymously.

### How part B went

The machine proved both requests by itself in under two hours. Getting the files off it took until the next morning:
the laptop slept for eight hours while the full request was being proved, and the machine was stopped while idle and
could not be reached again until that night. The proof of the full request was then copied off and verified, and the
serving run was made on the same machine; its files were copied off the next morning.

### Incidents and lessons

- A run of hours must not depend on the laptop staying awake and connected: either the machine does every step by
  itself and its results stay reachable, or the laptop is kept awake by arrangement.
- The first run of the exit test printed two paths of the laptop; corrected, and run again (the record, section 2).
- The first download of the model was not made by `scripts/m10-setup.sh`; the script's own download was
  then run in an empty clone (the record, section 1).
- The output of the proof of the full request lacks the GPU server's last line, `Destroying key`; the proof ended as
  it should. `model/m5_proof.py --permits` then ends the window with the last permit, and says so.

### What was built here

`specs/SPEC-0004`; `convert/intgpt2/gemma3/`; `crates/gemma3`, `crates/guest-gemma3`, `crates/verifier-gemma3`;
`Shape` in `crates/model`, `hint_len_of` and `checked_with_shape` in `crates/check`; `Arch` and `AnyModel` in
`crates/host`, `Layout::gemma3`; the commands of `crates/sp1` for either architecture; `scripts/m10-setup.sh`,
`m10-exit-test.sh`, `m10-gpu-runs.sh`, `serve-gemma3.py`, `serve-gemma3-gpu.sh`, and `--model gemma3` in the scripts
of M5; `model/m10_gemma3.py`, `model/m10_touched.py`, and in `model/m5_proof.py` the second model, `--m10` and
`--chunks`, in `model/serving.py` `--model` and `--m10`; tests with each.

### Not done

- No proof of GPT-2 was made on the machine of part B, so the two machines are compared only through the time per
  shard in the server's lines.
- The pass over the head matrix was not changed or measured in another order.
- The whole suite was not run for the record; the quick suite was (the record, section 12).

## 27 Nov 2026: M11 updated with what M10 found

After pull request #21 was merged, M10's record and the merged change were checked: GPT-2's program, `crates/verifier/src`, `crates/guest`, `crates/claim` and SPEC-0001 to SPEC-0003
are unchanged; `crates/check` and `crates/model` gained 207 lines and lost none; no tracked file names the rental
provider or a host; no file of the model is tracked (the largest new files are the synthetic fixtures, at
most 170,760 bytes).

`plan/BUILD-PLAN.md` gains the subsection "What M10 changed for M11": the claim stated with M10's finding on the
check, both architectures in Stage 2's results, the notice of the Gemma terms, Google's repository as the first
source of the model's files with the copy as the fallback, a note on symbolic links for Windows, what
ADDING-A-MODEL.md is written from, and two items of the roadmap. The working rules gain one for runs of hours on a
rented machine, from M10's incidents. `plan/ROADMAP.md` gains the two items.

The same day, further requirements went into M11's plan (`plan/BUILD-PLAN.md`): the README's look and voice,
chosen after the READMEs of fifteen projects were read (subsection "The README's look and voice"); both models'
proofs published as assets of a release (`plan/DECISIONS.md`, D-016); and the roadmap by stage, with rules that keep
it updatable (subsection "The roadmap by stage, made to be updated"). In that roadmap, Stage 3 is the inner-product
precompile and better compatibility with different models, and Stage 4 is a tensor unit with matrix multiplication
over weights in committed memory outside the VM.

## 27 Nov 2026: milestone M11, going public

Nothing was rented and nothing was proved. The record is `research/runs/M11-exit-test.md`; the checklist before
going public, with how each box was checked, is `plan/PUBLIC-RELEASE-CHECKLIST.md` at commit `eec4ad1`.

### What was done

- **The decisions applied.** D-013: `LICENSE-MIT`, `LICENSE-APACHE`, the licence field of every manifest; both
  guest programs are still the recorded files. D-014: no tracked file names the rental provider any more;
  `research/evidence/sp1-findings.md`, section H13, keeps a summary of its terms without quotations, and the
  reading as it stood is kept outside git; the rental index and every dollar figure computed from it are out of
  the evidence files, the documents, `model/designs.py`, `model/m2_guest.py` and the two transcripts that quoted
  their lines, with GPU-hours in their place. One more dollar figure, inside a quotation of a vendor's post, went
  with them. D-016: the two proofs of the full request copied under the names of the release into an ignored
  folder, their SHA-256 in `release/v0.1.0/SHA256SUMS`, the notes with the notice for Gemma, and
  `scripts/verify-release.sh`.
- **The README by stages**, with no milestone number: the figure "one prover, swappable ends", the table of the two
  full requests, "check a real proof yourself", the idea, four stages, "works with" and the table of what the
  second architecture touched, "run it", "why you might not want this yet", a roadmap by stage, related work.
  Stages 3 and 4 say "not estimated yet": no script re-bases the earlier rough estimates on the measured proofs.
- **Four figures**, SVG with CSS animation, written by `model/figures.py` from the figures that `model/public.py`
  derives from the records. Both scripts have a `--check`, which `scripts/test-all.sh` runs.
- **Three guides**: `INTEGRATION.md`, `ADDING-A-MODEL.md`, `CONTRIBUTING.md`; `BUILDING.md` brought up to date
  (symbolic links on Windows, the two sources of Gemma's files, the published proofs); `RESULTS.md` with a table of
  the milestones and the stage of each; `plan/ROADMAP.md` rewritten by stage with the rules that keep it.
- **`scripts/m10-setup.sh`** asks Google's repository first, with the login of whoever runs it, and falls back to
  the copy of M10, both held to what Hugging Face publishes for Google's repository.
- **`model/m10_touched.py`** compares with the commit that merged M10 by default, so that M11's own changes are
  not counted as the second architecture's.

### What was measured

In a fresh clone on the laptop, `scripts/verify-release.sh` verified both proofs in 42.50 s, the builds of the two
verifiers (22.19 s and 17.94 s) included; the verifications themselves took 0.55 s for GPT-2 124M and 0.38 s for
Gemma 3 270M, and each of the ten changed copies of each proof was refused for its reason (measured, one run). In a
first clone, lost to a restart of the laptop, 46.14 s, 0.38 s and 0.73 s had been read (not recorded).

### What was found

- **The two set-up scripts did not commute.** Run after `scripts/m10-setup.sh`, `scripts/m1-setup.sh` removed
  SentencePiece from the Python environment, and one test of the second architecture then failed inside the exit
  test of M1. A fault of M10, where the whole suite was not run; found in the first fresh clone;
  `scripts/m1-setup.sh` now leaves the package in place.
- **Searches that could not fail.** The first searches for dollar figures and internet addresses used a
  pattern that this git reads otherwise, and matched nothing whatever the files held. They were made again by a
  script that reads the files itself (the record, section 8).
- **Google's repository still refused** this project on 27 Nov 2026, so of the first source of Gemma's files only
  the refusal, a wrong file and the fallback were tried.
- **The history holds what the files no longer do**: the provider's name and the rental index in the tree of 176
  commits. Listed in the record and in the pull request; nothing rewritten.

### Decided

The release `v0.1.0` and the switch to public wait until the open items of stage 2 are done
(`plan/ROADMAP.md`); the pull request of M11 makes neither. The README's section on checking a real proof stays
as it is until then. Three of those items change both guest programs, so the release will need new proofs.

### Not done

- A download from Google's repository that succeeds.
- The figures looked at on GitHub's own pages, in both themes.
- Anything on the repository itself: its visibility, description, topics, the release and its tag are the
  maintainer's.

### Independent review, and corrections

Two independent reviews read the branch as strangers, each in a clone of its own, three times (the record, section
10). First, at `fdf1777`: one found no wrong number and 12 other things, two of them serious (the first figure drew
the guest program as fixed, and the README's first sentence claimed more than a proof gives); the other found 14,
three serious (the history, sentences that still described the rental provider too closely, and
`scripts/m10-setup.sh`, whose one command to Google's repository ran under the offline setting of every script and
could never have succeeded). Corrected in commit `b6036af`. Second, at `20558fb`: 4 and 10 findings, one serious
(more sentences of the same kind, two of them written by the correction); among them five places in
`docs/03-prior-art.md`, `docs/04-zkvm-choice.md` and `docs/01-baseline.md` where a statement about another project
lacked a source or a grade, found by a reading of about 145 such statements that the first review had left out.
Corrected in the commit after it (`7d09432`). Third, at that commit: the corrections confirmed, and four small
findings (a search of the record that counted its own line, one more sentence of this log, a sentence of the record
that went beyond a reviewer's question, and a line of `docs/04-zkvm-choice.md` on Jolt), corrected in the last
commit of the branch.

## 28 Nov 2026: milestone M12 planned, Stage 2 complete before going public

Decided: Stage 2 is finished before the release and before the repository goes public (`plan/DECISIONS.md`, D-017).
Milestone M12 was written into `plan/BUILD-PLAN.md`. M12 has four items: the GPU server's permit (H15), several
requests in one proof, the order of the check's pass over a weight matrix (H16), and a control on the machine of
the proofs. They are done on both architectures, with part A on the laptop and part B on one rented machine. D-017
amends D-016: the release `v0.1.0` comes after M12 and carries M12's proofs. Poseidon2 for the model commitment was
considered and left out: once requests are batched it would save about one or two percent of a full request
(estimate), and `sha256sum` keeps the commitment checkable with a standard tool, so D-011 holds.

The plan's estimates, to be replaced by M12's measurements:
- on the full request, about 1.1 to 1.5 times faster for GPT-2 and 1.2 to 1.8 times for Gemma;
- on short requests in batches of eight, about 3 to 5 times cheaper per request;
- the multiple stays near 10^4 to 10^5 on the full request.

The plan was written on its own branch, beside M11's pull request, and is rebased onto `main` after M11 is merged.
The milestone tables and `plan/ROADMAP.md` gain M12 at that point, because M11 rewrites them.

## 28 Nov 2026: milestone M12, part A: the pass in blocks, several requests in one proof; part B not started

On the branch `m12-stage2-2026-11-28` from commit `69d6616`, the last of `main` before M12. The record is
`research/runs/M12-exit-test.md`. Part A, on the laptop, is done. Part B, on a rented machine, had not started when
this entry was written (it was made the same day: the next entry). Everything part B needs is written and
committed; what is open is at the end of this entry.

### What was done

- **Item 3, the order of the pass over a weight matrix.** `crates/check/src/field.rs`, `pass`: block after block
  of 1,024 rows, inside a block column after column, two rows a step, each sum kept over the integers and reduced
  once. The old order stays as `pass_by_columns`. Every value is the same in both orders: on matrices around a
  step and a block and at the largest terms, on every matrix of the six synthetic models, and on the 49 weight
  matrices of GPT-2 124M and the 73 of Gemma 3 270M with the challenges of each recorded run (the lines
  `PASS-ORDERS`, none differing).
- **Item 2, several requests in one proof.** The claim is a batch of 1 to 256 requests with a version field
  (`crates/claim`); the hints of a batch are those of its requests in order, with one digest and one seed (tag
  `intgpt2-check-v3`); a product with a weight matrix keeps its challenges and its pass from one request to the
  next; the attention checks share their challenge vectors and start their sums again with each request
  (`Checked::batch`, `Checked::begin`); both guests run the requests in turn and commit one digest of logits for
  each; the verifier takes one request file per request and prints each request it accepts. SPEC-0001, section
  9, and SPEC-0002, section 10. The Python oracle and the tracked vectors were made again with the new seed.
- **The benchmark's documents**, read before item 2 was built (`research/evidence/benchmark-batching.md`): they
  do not require one proof per request, they hand a session's requests to the prover in one call, and they count
  a proof that covers several replies once; they do not say outright that one proof may cover several requests.
  Both forms were built: one request is a batch of one.
- **Item 1 made ready.** `patches/sp1-gpu-server-v6.10.0-permit.patch` and `scripts/m12-gpu-server-build.sh`. The
  patch applies to SP1 at `d83ed91`; its two added functions compile and behave on their own; it was not built,
  because the laptop has no CUDA.
- **The scripts of part B**: `scripts/m12-bundle.sh`, and `scripts/m12-gpu-all.sh`, the one script the machine
  runs, which packs one archive of results after every step and never stops the machine.
- **`model/m12_stage2.py`**, and the cost statement of part B in machine-hours.

### What was measured (SP1's executor, one run each; derived figures by `python3 -I model/m12_stage2.py`)

| | GPT-2 124M | Gemma 3 270M |
|---|---|---|
| One request of 16 + 16 tokens: cycles; prover gas | 3,008,618,984; 4,223,989,121 PGU | 6,493,188,096; 9,133,693,194 PGU |
| Against the program before (M7, M10) | -5.65 %; -2.83 % | -5.72 %; -3.13 % |
| One request of 512 + 512 tokens | 18,647,821,305; 21,435,735,219 PGU | 29,966,891,601; 38,160,813,209 PGU |
| Against the program before | -1.00 %; -0.84 % | -1.53 %; -1.03 % |
| Eight requests of 16 + 16 tokens in one run, per request | 663,111,378; 824,156,561 PGU | 1,403,298,853; 1,788,578,117 PGU |
| The same against one request alone | 4.537 and 5.125 times less | 4.627 and 5.107 times less |
| Two requests of 512 + 512 tokens in one run, per request | 17,279,310,212; 19,373,409,191 PGU: 1.079 and 1.106 times less | not run: more memory than the laptop has |
| The part of a run paid once, 16 + 16 tokens | 2,680,580,121 cycles, 89.1 % | 5,817,016,278 cycles, 89.6 % |

The plan's stop rule (a new program costs more cycles or prover gas than the old one on any request) did not
fire. The plan's lower bounds for the part paid once, 2.68 x 10^9 and 6.13 x 10^9 cycles, were of
the programs before M12; with the new pass that part is 2.68 x 10^9 and 5.82 x 10^9. Its estimate of 3 to 5
times per request for a batch of eight is, in the executor's prover gas, 5.1 times for both models. Its
estimates of proving times are not replaced: nothing was proved.

### What was found

- **The executor cannot show what item 3 was made for.** The new order is meant to cut the number of shards of a
  proof of Gemma 3 270M, and SP1's executor reports cycles and prover gas, which count a first touch of memory on
  another cadence than the shards (H16). The cycles fell because the loop has 35 instructions for two steps
  where it had 19 for one; whether the shards fall is for part B.
- **A pure reordering would have cost cycles.** Adding a block's part into the sums costs a few instructions per
  block and column, so with the old loop the new order would have taken slightly more cycles than the old one
  and fired the plan's stop rule. The loop was therefore also written two rows a step. The values are the same
  integers; this goes beyond "only reorders memory reads", and is said here for that reason.
- **The requests of a batch share the challenge vectors of the attention checks**, not only those of the weight
  matrices: a vector is a function of the seed and the label, as before, and each request starts its own running
  sums. This kept the derivation of SPEC-0002, section 6, as it was, apart from the seed's message. That the
  sketch of section 9 carries over is not argued; no security claim is made.
- **The claim's version field keeps the two encodings apart**: the old one began with the mode, 0 or 1, and
  the new one begins with 2, so both guests refuse every claim of the old encoding at its first field (tested in
  SP1's executor, `crates/sp1/tests/batch.rs`).
- **Three scripts held the first program to the record of M7** (`m4-`, `m5-` and `m10-exit-test.sh`), and
  `model/m10_gemma3.py` held that record to `program.txt`. They now name the record of M12, and the model script
  the record of M10.

### Open

- **Part B was not started.** What is ready: the bundle is made by `scripts/m12-bundle.sh --baseline FOLDER`, and
  the machine runs `m12-gpu-all.sh`. The list is estimated at 6.3 machine-hours, 8.2 with a margin of 30 %
  (`python3 -I model/m12_stage2.py`, projected and estimated). Items 1 and 4, the proofs of the new programs,
  the batch proved, the serving runs, the release's files and the two independent reviews all wait for it.
- **The benchmark and batches.** Whether one proof file may be released for several requests of a session is
  not said in the documents read (`research/evidence/benchmark-batching.md`, rows 4 and 7). It matters only to an
  adapter, which this repository does not have.
- **The README's "Check a real proof yourself"** still names the proofs of M9 and M10, which the verifiers of
  this branch refuse for their program; they verify at commit `69d6616`. It is rewritten with part B, when M12's
  proofs exist.

### Not done

- Everything of part B: the patched server built and measured, the control, the proofs of the new programs, the
  batch of eight proved, two full requests of Gemma 3 270M in the executor, the serving runs.
- The release `v0.1.0` prepared with M12's proofs; the two independent reviews; the pull request.
- The whole suite (`scripts/test-all.sh` without `--quick`): the quick suite was run.

## 28 Nov 2026: milestone M12, part B: both models on one rented machine; the release's proofs

Part B of `plan/BUILD-PLAN.md`, "Milestone M12", on the branch of part A. The record is
`research/runs/M12-exit-test.md`; the derived figures are `python3 -I model/m12_stage2.py --proofs`. No security
claim. Gemma 3 270M is Google's model, released under the Gemma Terms of Use (https://ai.google.dev/gemma/terms).

### What was done

- **The machine.** One rented machine with one NVIDIA L40S. The laptop started `scripts/m12-gpu-all.sh` there
  from the bundle of commit `6a1b4f7` and copied the machine's archive after every step. The script ran 24,438 s,
  6.79 hours, against the 6.3 machine-hours estimated.
- **Thirteen runs, each ending with a proof verified on the machine**: the smallest proof (a synthetic model,
  to try the prover), the control of both models, the programs of M12 with the released GPU server and with the
  patched one, the patched one with its change switched off and with eight pinned buffers (GPT-2 124M only), a
  batch of eight requests of each model, and the full request of each model. Then two requests of 512 + 512
  tokens of Gemma 3 270M in the executor, which the laptop has not the memory for, and both serving runs.
- **Every proof verified on the laptop** by `scripts/m12-verify.sh`: 12 proofs, 114 changed cases refused, the
  proofs of the control with the code of the baseline commit `69d6616`.
- **The release `v0.1.0` prepared with M12's two proofs of the full request** (not created): the files in the
  ignored `out/release-v0.1.0/`, their SHA-256 in `release/v0.1.0/SHA256SUMS`, the notes rewritten.
  `scripts/verify-release.sh` in a fresh clone: 39.69 s.

### What was found

- **The machine was slower than those of M9 and M10**: the programs before M12 took 1.328 (GPT-2 124M) and
  1.191 (Gemma 3 270M) times as long on 16 + 16 tokens as they had there, with the same settings and the same
  numbers of shards (derived, one proof on each). Its container had a quota of 30.72 CPUs. Without the control
  the full requests of M12, 3,185.269 s and 5,627.036 s, would have read as a loss against 2,484.701 s and
  5,254.337 s.
- **The programs of M12 did what H16 suggested of item 3** (they hold items 2 and 3; none with item 3 alone was
  proved). On that one machine, 16 + 16 tokens: Gemma 3 270M 0.705 times the time
  with 1,230 shards against 1,873; GPT-2 124M 0.953 times with 559 against 594. The two models now take the
  same seconds per unit of prover gas there, and Gemma 3 270M's full request took 1.767 times GPT-2 124M's time
  for 1.780 times the gas, where the proofs of M10 and M9, on two machines, stood at 2.115 times.
- **Item 1 showed no gain.** The patched GPU server took 0.996 times the released one's time over both models;
  the permit was held 98.2 % to 99.0 % of the time with either. Eight pinned buffers took 1.029 times the
  patched build's own time. The estimate "at most about a quarter" is replaced by this.
- **Item 2 as proofs**: per request of a batch of eight, 109.928 s and 246.809 s, 4.883 and 4.708 times cheaper
  than one alone, a little under the 5.125 and 5.107 times of the prover gas.
- **The multiples went up, not down**: 9.93 x 10^4 and 1.27 x 10^5 with the serving runs of the same machine,
  against 8.02 x 10^4 and 1.20 x 10^5. The machine proved 1.328 and 1.191 times as slowly and served only 1.036
  and 1.010 times as slowly as the machines of the earlier serving runs (a likely reason, not measured:
  serving is mostly the card's work, and the card is the same model). Against the earlier
  proofs at the control's ratio the programs of M12 took 0.965 and 0.899 times the time (a projection from one
  pair of runs).
- **The machine's rule for "the better server" chose the patched one on a difference of 0.4 %.** So the batches,
  the full requests and the release's two files are proofs made with the patched server. Every document that
  shows one of their figures says so, and says that the zkVM, its proof system and its verifier are SP1's own.

### What changed in the repository, beside the documents

- New: `scripts/m12-verify.sh` (every proof of the machine's archive verified here) and `model/m12_proofs.py`
  (`model/m12_stage2.py --proofs`: the figures of part B from the record, with tests on a made-up record that says
  so). `scripts/m5-gpu-verify.sh`: a proof file with one bit changed may be refused as a file that does not decode.
- `model/public.py` and `model/figures.py` take the newest proof of each model, with its own serving run, from the
  record of M12. `scripts/m12-exit-test.sh`, step 6, reads the proofs of M9 and M10 from `out/m12/earlier-proofs`.
- Documents a result contradicted: `ADDING-A-MODEL.md` ("it is on the roadmap and not done", of the pass),
  section H15 of the SP1 findings (the patch "written down and not made"), H16 ("nothing was measured"), and the
  README's "changes nothing in it" about SP1.

### Open

- **Which proofs lead the README**: the newest, which are the release's, or the fastest (M9's for GPT-2 124M).
  The README now leads with the newest and names the fastest beside them.
- **The release's proofs are patched-server proofs.** If the release should hold proofs made with SP1's
  released server, both full requests must be proved again (done the same day: the next entry).
- **Why the machine proved more slowly is not established.** Its quota of 30.72 CPUs was under the 32 the plan
  asked for (the script read 30.72 once it ran), and lies between M9's 40.96 and M10's
  30.60; the quota held its processes back in far more periods than on those machines. On the roadmap as
  "later": find out which property of a machine matters before the next rental.
- The points of part A stand: item 3 is two rows a step, more than a reordering; a batch's requests share the
  attention checks' challenge vectors; whether the benchmark counts a proof of several requests.
- Found by the two independent reviews and listed in the record: the seed's tag and message changed for every
  request, a single one too, although the plan lists the derivation of the challenges under what must not
  change; whoever verifies one request of a batch needs every request of it.

### Not done

- The full request with the released server or with the programs before M12 on this machine; a batch of full
  requests as a proof; a second proof of anything.
- The whole suite (`scripts/test-all.sh` without `--quick`): the quick suite was run.

## 28 Nov 2026: M12, after the exit test: both full requests again, SP1's released GPU server, a faster machine

Made after part B, because the machine of part B was slower than those of M9 and M10, and its full requests were
made with the patched GPU server. The record is
`research/runs/M12-full-requests.md`; the derived figures are
`python3 -I model/m12_stage2.py --proofs research/runs/M12-full-requests.md`. No security claim.

### Done

- `scripts/m12-gpu-all.sh` got options: `--released-only`, `--skip-batch`, `--skip-executor`,
  `--skip-new-short`, `--min-cpus N` (stop if the container's quota is smaller) and `--gate-control S` (prove
  the control of GPT-2 124M first, and stop if it took more than S seconds). Tried in a container on the
  laptop before a machine was rented.
- **Machine 2** (a quota of 53.76 CPUs): the control of GPT-2 124M in 448.967 s, 1.052 times M9's 426.886 s,
  over the gate of 440 s set for it; the script stopped there.
- **Machine 3** (a quota of 40.96 CPUs): the control in 423.634 s (GPT-2 124M) and 1,278.247 s (Gemma 3 270M),
  0.992 and 0.921 times the times of M9 and M10; the full requests with the programs of M12 and SP1's released
  GPU server in 2,466.357 s and 4,340.115 s (measured, one proof each); both models served on it.
- Every proof of a real model of both machines verified on the laptop: machine 2's one proof with 11 changed
  cases refused, machine 3's four with 42 (`scripts/m12-verify.sh`).
- The release's two files are machine 3's proofs of the full request; `scripts/verify-release.sh` in a fresh
  clone took 39.51 s.
- `model/m12_proofs.py` reads a record of several machines, each under a heading `## Machine N: `;
  `model/public.py` reads the later record, and its `headline` is the lowest multiple of each model
  (`plan/DECISIONS.md`, D-018, decided this day); `model/figures.py` fills that mark.

### Found

- **Gemma 3 270M's full request is proved faster than at M10 by more than the machine explains**: 0.826 times
  the time, on a machine that took 0.921 times as long on the control; 0.896 times at that ratio (projected,
  one pair of runs). Its multiple is 1.11 x 10^5, with the serving run of the same machine; M10's was
  1.20 x 10^5.
- **GPT-2 124M's full request shows no gain in proving time from the programs of M12**: 0.993 times M9's time
  on a machine that took 0.992 times as long on the control. The short request had shown 0.953 times on the
  machine of part B, and part B's record had projected 0.965 times for the full request. One pair of runs on
  each machine does not say whether the difference is the request or the machines.
- **A faster machine does not lower a multiple by itself.** Machine 3 served GPT-2 124M in 2.6460 x 10^-2
  GPU-seconds per reply, 0.855 times that of the serving run of 23 Nov 2026, so the newest multiple of GPT-2
  124M is 9.32 x 10^4, above M9's 8.02 x 10^4, which was derived with a serving run on another machine than
  its proof.
- **The two models prove at nearly one rate per unit of prover gas on one machine**: 115.058 and 113.732 s per
  10^9 PGU on the full request; Gemma 3 270M 1.760 times GPT-2 124M's time for 1.780 times the gas.
- Nothing here compares the patched GPU server with the released one: the two machines differ by as much as
  the proofs.

### Decided

- The README leads with the lowest multiple of each model: 8.02 x 10^4 (GPT-2 124M, M9) and 1.11 x 10^5
  (Gemma 3 270M, machine 3), with no note on GPT-2 124M's row under the first table; the notes are under the
  table of every proof and in `RESULTS.md`. D-018. The release carries the newest proof of each model, made with SP1 as
  released.
- Three machines were used for M12 where the plan allowed two.

### Not done

- The programs of M12 on 16 + 16 tokens, a batch, or the patched server on machine 3; the full request on
  machine 2; a second proof of anything.
- Why one rented machine proves faster than another: not established; on the roadmap.

## 29 Nov 2026: milestone M13 planned, the costing of Stage 3's precompile

M12 was merged on 28 Nov 2026 (pull request #25). Decided: Stage 3 is next, starting with its costing
(`plan/DECISIONS.md`, D-019). Milestone M13 was written into `plan/BUILD-PLAN.md`. M13 reads SP1's precompile path and records it (H17), measures the check's
sums through SP1's existing 256-bit multiply-add in the executor (a variant behind a feature, never the recorded
program), projects a dedicated inner-product table with a script, and lists what a fork of SP1 takes. It needs no GPU
and changes neither guest program, so the release `v0.1.0` is not affected; whether the release and going
public wait for M13 is pending (P-10).

Read in SP1's source on 29 Nov 2026 while planning, for M13 to check (file and line in the plan):
- SP1's GPU prover builds a table that has no GPU trace generator on the CPU, and interprets every table's constraints
  with generic kernels, so a new table needs no CUDA;
- a new table changes the map of recursion keys, which is built from the core machine's shape, and the root of that
  map, which `sp1-verifier` hard-codes, so a fork includes the verifier.

The plan's estimates, to be replaced by M13's figures:
- the 256-bit path gains little or nothing;
- a dedicated table about 1.3 to 1.7 times less on the full request;
- at most about 2 times fewer cycles if it cost nothing (arithmetic on M12's shares).

## 29 Nov 2026: milestone M13, the cost of an inner-product precompile in SP1

Milestone M13 of `plan/BUILD-PLAN.md`, on the laptop, from `main` at `042ad5b` on the branch
`m13-stage3-costing-2026-11-29`. Nothing rented, nothing proved, no fork of SP1 built, SP1 the pinned crates
`=6.10.0`. The record is `research/runs/M13-exit-test.md`; the derived figures are `python3 -I model/m13_precompile.py`.
No security claim.

### Done

- **The baseline**: the quick suite, both programs of M12 and their keys, the release's two proofs verified.
- **Section H17** of `research/evidence/sp1-findings.md`: SP1's 256-bit multiply-add, its table and how the gas model
  and the sharding count it; what a new table takes in 6.10.0; the map of recursion keys (185,862 keys, counted in the
  release's files and derived from the clusters of tables) and the verifier's root; the GPU prover's fallback for a
  table without CUDA code.
- **The variant** `crates/check/src/wide.rs`, behind the feature `sums-uint256`, never a recorded program: every sum of
  the check through `syscall_uint256_mul_with_carry`, both challenges in two lanes of 128 bits of one call, signed
  values by an offset. With the feature `sums-uint256-selftest` each sum is also made by the loop and must be equal.
  `scripts/m13-runs.sh` measures both on both models and both requests in SP1's executor, beside the recorded programs.
- **`model/m13_precompile.py`** with its tests (`tests/m13/`): the variant beside M12, what the loops cost a term, and
  the projection for a dedicated table; `model/guest_loops.py --m13`; the variant's bounds in `model/m3_bounds.py`.
- **The documents**: `docs/02-designs.md` ("From design 2 to design 3": the measured and projected figures, what a fork
  takes, the estimate in days), the README's Stage 3 through `model/public.py` and the stages figure, `plan/ROADMAP.md`,
  `RESULTS.md`, `docs/05-open-questions.md`, `crates/README.md`, `BUILDING.md`, `CLAUDE.md`; the open question
  as `plan/DECISIONS.md`, P-11.

### Found

- **SP1's own 256-bit multiply-add costs more prover gas than the loop**: 1.059, 1.110, 1.059 and 1.087 times on the
  16 + 16 and 512 + 512 tokens of GPT-2 124M and Gemma 3 270M, for 0.72 to 0.86 times the cycles (measured). A call is a
  row of 477 columns and the `ecall`'s; a term costs 17.3 to 17.4 PGU through it in the pass and the sums of the
  products with a weight matrix (17.5 to 19.6 in the attention checks) against 16.267 by the loop's 18 instructions
  (derived). Every sum was the loop's, shown by the self-test on all four requests.
- **A dedicated table projects to 1.17 to 1.46 and 1.15 to 1.38 times less prover gas** on the two full requests,
  1,689 to 2,103 s and 3,148 to 3,785 s of proving at the rate of M12's third machine, multiples of 6.38 x 10^4 to
  7.95 x 10^4 and 8.05 x 10^4 to 9.68 x 10^4 there (projected). The ceiling, sums that cost nothing, is about 1.62 and 1.51
  times in gas with every row of memory kept (projected), while it is 1.96 and 1.90 times in cycles (derived): the loops cost 0.900 and 0.904 PGU a cycle against the
  run's 1.150 and 1.273. The plan's ceiling of about 2 was in cycles, and its 1.3 to 1.7 gave no unit. Of the
  variant's change in gas the method explains 50 % and 38 % on the full requests; if a table bore the rest as well,
  the lower bound would be 1.35 and 1.28 times.
- **Three points of the plan's reading of SP1 were corrected** (H17): the 256-bit call's events stay in their shard,
  so its words are not counted again when an instruction touches them next; `sp1-verifier`'s verifier of compressed
  proofs reads its root from `vk-artifacts/verifier_vks.bin`; not every table has a user twin (22 of the 72 have none;
  a twin is needed only for mode `mprotect`, which the release's map is built without). Beside them, SP1
  counts a fixed number of rows for each call of a table, so a dedicated table takes a fixed number of terms a call,
  and SP1's guide to adding a precompile is not the code of 6.10.0.
- **Building it**: about 6.5 to 10.5 days and 3 to 4 GPU-hours (estimates), against the plan's 4 to 8 days.

### Incidents and lessons

- The first run of `scripts/m13-runs.sh` measured a variant that cleared a 256-bit buffer before every call, 15
  instructions a term where 11 suffice; it was stopped and everything run again. A variant that stands in for
  an operation must be read in its disassembly before it is measured.
- `tests/m5/test_scripts.py`: two tests of the memory guard failed on this machine after passing at the baseline the
  same night, because macOS compressed the test's 1,200 MiB of one repeated byte below the 1 GiB limit. The test's
  child now writes random bytes.
- In zsh a variable that holds two words is one argument; loops over such lists were run under `bash -c`.

### Open

- **P-11**: build the table in a fork of SP1, or not (the figures are in the record). Settled the same day, below.
- **P-10**: when to make the release; M13 changed no program, so the release's files are as M12 left them.

## 29 Nov 2026: no inner-product table for now (D-020)

- **P-11 settled with option (b), not now**, after M13's figures: no fork of SP1 is built for Stage 3's
  table; the variant and the projection stay (`plan/DECISIONS.md`, D-020).
- **The README states the projection's best case only**: 1.46 and 1.38 times less prover gas,
  6.38 x 10^4 and 8.05 x 10^4 times serving (projected, the best case, with its assumptions). `model/public.py`
  prints and checks those lines and `model/figures.py` draws a mark at each instead of the range; the range stays in
  `RESULTS.md`, `plan/ROADMAP.md`, `docs/02-designs.md` and the record. The roadmap moves the table to later.
- P-10, when to make the release, stays open.

## 29 Nov 2026: the README polished before going public (D-021, D-022)

Changes made one at a time; nothing measured, proved or rented.

- **The README, rewritten for strangers.** A new opening ("a tool for verifiable inference"); the first table with
  plain units (minutes, MB, 80,200x) and a fidelity column, its note as three short points (the benchmark serves on
  H200s, serving not tuned, set-up time left out, the target 10,000x or less); the story "The problem, and our
  approach" (the risk of a swapped or downgraded model, FlashProve, SASH and DeepProve named, the general-purpose
  route, the plan of spot checks with its condition and no security claim); "Check a real proof yourself" around its
  commands; "How it works".
- **The stages and the roadmap became one section** (D-021): one table and one figure with each model's first
  proof and its lowest multiple; the proofs of M12's slower machine and GPT-2 124M's newest proof left the README
  and stay in `RESULTS.md`, `INTEGRATION.md` and the records. One sentence keeps what D-018's notes said: GPT-2
  124M's best is of the program before M12, served on another machine, and its newest proof shows no gain.
- **"Works with", "Run it", "Why you might not want this yet" and "Related work" left the README** (D-022); what
  it still needs of them is said elsewhere in it, the limits as work not done yet.
- **Figures.** `docs/figures/one-prover.svg` redrawn (no overlapping lines; the proving hardware as its own swapped
  end, a CPU for tests and an NVIDIA GPU for the real models) and `docs/figures/stages.svg` redrawn as one row per
  stage. `model/public.py` derives the plain multiples and checks each figure where the README now states it; the
  table of what the second model touched is checked in `ADDING-A-MODEL.md`.
- `docs/06-sources.md` lists FlashProve's and SASH's repositories, named in the README, not read here.
- **An invitation to contribute.** The README gained "Get involved" (issues as the way in, where help counts most:
  a review of the check, a third model, a lower multiple, other hardware, a number checked again), and
  `CONTRIBUTING.md` opens with the same.

## 30 Nov 2026: the release `v0.1.0`, and the repository public (D-023)

The roadmap's "Now", item 1. No program changed; nothing proved or rented.

- **The release.** [`v0.1.0`](https://github.com/darshankabariya/zkvm-inference/releases/tag/v0.1.0), made with the
  commands of `release/README.md`; its tag at `160091d` (`main` after #30). Its assets: the two proofs of
  `release/v0.1.0/SHA256SUMS` (1,276,763 and 1,276,765 bytes) and `release/v0.1.0/NOTICE-gemma.txt`. Before it,
  `shasum -a 256 -c` gave OK for both files, and `scripts/verify-release.sh` with them in place printed
  `BOTH PROOFS VERIFIED`.
- **Checked while the repository was still private:** a fresh clone at the tag, the proofs fetched with
  `gh release download` (logged in), `scripts/verify-release.sh`: `BOTH PROOFS VERIFIED, 10 CHANGED CASES REFUSED
  FOR EACH`.
- **The exit test, after the switch to public.** Without a token, curl got the README and the three assets (HTTP
  200, the sizes above). A fresh clone over HTTPS with no credentials (no credential helper, no git configuration),
  at the tag, with nothing in `out/`: `scripts/verify-release.sh` downloaded both proofs, held each to `SHA256SUMS`,
  built both verifiers and ended with

  ```
  M5 GPU PROOF VERIFIED, 10 CHANGED CASES REFUSED

  BOTH PROOFS VERIFIED, 10 CHANGED CASES REFUSED FOR EACH
  ```

  in 42 s on the Apple M4 Pro laptop, Rust crates already downloaded (measured, one run). A refusal shows that
  this change was refused, and nothing about changes that were not tried.
- **Also:** Discussions and private vulnerability reporting (`SECURITY.md`) turned on; five issues opened from the
  drafts of #29 (#31 to #35: a third model, Stage 3's table, Stage 4's tensors, Q8, Q11); a CI workflow for the CPU
  steps of `scripts/test-all.sh` (`.github/workflows/cpu-tests.yml`).

## 1 Dec 2026: the two guest programs tracked, to build the prover without SP1's toolchain

- **What:** `programs/intgpt2-guest` (206,464 bytes, SHA-256 `7a0edb48...08ae`) and `programs/intgemma3-guest`
  (223,344 bytes, `452ebb60...20db`), the files built on the development machine for the programs of
  `crates/verifier/program.txt` and `crates/verifier-gemma3/program.txt` (sizes and hashes measured; equal to both
  records). `scripts/place-programs.sh` checks each against its `program.txt` and copies it where `crates/sp1`'s
  build reads it; with `SP1_SKIP_PROGRAM_BUILD=true` that build then needs no `sp1up`. `scripts/m5-gpu-setup.sh`
  did the same with the files of its bundle since M5.
- **Why:** a machine without SP1's toolchain can now build the command that proves from a public commit, for
  example a container that builds offline after one download stage. Neither file holds a weight, a hint, a proof
  or a path of the machine that built it (`strings` found none; `crates/sp1/tests/program.rs` requires the last).
- **Test:** `tests/programs/test_programs.py`, in step 9 of `scripts/test-all.sh` and in the CPU workflow: both
  files against their records; the script accepts them, places them, and refuses a changed byte, a missing file
  and an unknown option.

## 2 Dec 2026: item 6, the benchmark adapter rehearsed on one rented H200

- **What:** the adapter for the inference-proofs benchmark, a draft in a fork
  (https://github.com/darshankabariya/inference-proofs/pull/1, commit `25f6e5a7`, pinned to this repository's
  `b428baf`), ran from start to end on one rented NVIDIA H200: the steps of its Dockerfile natively, then
  `setup`, `commit`, `prove` of the full request of GPT-2 124M with the prover bound to 15 CPUs, `verify` with no
  GPU, and `perturb`. Record: `research/runs/adapter-rehearsal.md`.
- **Found:** proved in 2,680.421 s, of which 2,653.367 s in SP1's prover; the proof has 1,276,763 bytes; `verify`
  gave `accept` in 0.217 s (measured, one run). The reply and the commitments of W and W' are those of the
  adapter's run on the development laptop. Two things would stop `prove` in the benchmark's runner as it stands:
  SP1's executor used up to 3.34 GiB of `/dev/shm`, where the runner leaves Docker's 64 MB; and SP1 writes its
  native executor to `temp_dir()` and runs it, where the runner's `/tmp` is `noexec`
  (`research/evidence/sp1-findings.md`, H18).
- **Before it, on the development laptop:** the same steps in an x86-64 container (emulated, no GPU) found that the
  converter reads the model through `safetensors.numpy` (`convert/intgpt2/floatmodel.py`, line 16), so the
  adapter's image installs safetensors 0.8.0, the version of `convert/uv.lock`, beside NumPy.
- **GPU-hours:** 1.051 for this run; 1.603 for item 6 in all, over four starts, 40 % of its cap of 4
  (`python3 -I model/adapter_rehearsal.py`; derived). Three starts ran nothing: two on 30 Nov, and one on 2 Dec
  that the machine refused at SSH ("bad ownership or modes for file /root/.ssh/authorized_keys"); a start-up
  script that keeps that file the owner's and private let the fourth in.
- **Not:** a session of the benchmark, which item 6's exit test asks for: the run was outside its harness and
  its image. The time is of one machine and is set beside no other's.

## 3 Dec 2026: GPT-2 124M on one RTX PRO 6000 Blackwell Server Edition, stopped at the gate

- **What:** does one NVIDIA RTX PRO 6000 Blackwell Server Edition prove GPT-2 124M's full request faster than the L40S
  of machine 3 of M12? The same script, programs, settings and released GPU server as machine 3, with a new option
  `--gpt2-only` of `scripts/m12-gpu-all.sh` and `scripts/m12-bundle.sh` (tests in `tests/m5/test_scripts.py`), and a
  gate set before the rental: the control of 16 + 16 tokens at most 368 s, machine 3's 423.634 s over 1.15. Record:
  `research/runs/rtx-pro-6000-gpt2.md`.
- **Found:** SP1 6.10.0's released GPU server runs on compute capability 12.0 (`research/evidence/sp1-findings.md`,
  H19). The control took 457.089 s, so the run stopped before the full request: machine 3's time over this
  machine's 0.927 (`python3 -I model/rtx_pro_6000.py`; derived). The card held the GPU permit for the core shards
  218.8 s against 267.3 s, and for the normalize proofs 190.5 s against 124.7 s; the container's quota of 34.56
  CPUs held it back in 627 of 4,717 periods, machine 3's of 40.96 in 24 of 4,318 (measured).
- **GPU-hours:** 0.347 billed (measured).
- **Not:** the full request, a serving run or a multiple on this card; a figure for the card rather than this
  machine (machines with one card differed by up to 1.33 times on the control).

## 7 Dec 2026: decision D-024, a laptop test first

- D-024 (`plan/DECISIONS.md`): item 11 now (milestone M14, the prover gas of verifying a tensor proof inside the
  guest, on the laptop), and its figure chooses how Stage 4 is built; item 9 moves to Next, reworded; Q25 to Q28 added
  to `docs/05-open-questions.md`. Documents only, nothing measured; done in a private copy, published later.

## 7 Dec 2026: milestone M14, the prover gas of verifying a tensor-style proof in SP1's guest

Item 11 of `plan/ROADMAP.md` (D-024), on the laptop, on the branch `m14-verifier-gas-2026-12-07` from the commit of
D-024 (`9ac1bdc`). Nothing rented, nothing proved, no existing crate or program changed, SP1 the pinned crates
`=6.10.0`. The record is `research/runs/M14-exit-test.md`; the derived figures are `python3 -I model/m14_verifier.py`.
No security claim.

- **Done**: `spike/m14/`, a workspace of its own (a library shared by a guest and its host, 44 measurements, each two
  runs in SP1's executor with gas on); `model/m14_verifier.py` with its tests (`tests/m14/`);
  `scripts/m14-exit-test.sh`; section H20 of `research/evidence/sp1-findings.md` (SP1's WHIR and BaseFold verifiers,
  their parameters and Merkle trees, read for what a verifier hashes).
- **Found**: a Merkle level of Poseidon2 costs 97.48 PGU and of SHA-256 2,251.92; a sumcheck round over KoalaBear^4
  with a transcript of Poseidon2 767.6 and 1,160.9 PGU (degree 2 and 3); an element of an inner product 194.369 PGU;
  a byte of a proof hashed with Poseidon2 2.317 PGU (measured runs, differences derived). Added up for a full
  request: 8.70 x 10^6 to 1.83 x 10^7 PGU for GPT-2 124M and 1.46 x 10^7 to 2.28 x 10^7 for Gemma 3 270M, under
  3 x 10^8, the band of build B in D-024 (derived). Under two conditions, each of which alone goes over 10^9: two
  openings a request rather than one a claim, and a model commitment fixed once per model rather than the SHA-256 of
  the weights file hashed in every request (D-009).
- **Incidents**: the script first refused the record's byte hashes by one call. The run without a proof still hashes
  an empty input once, so the expectation is the difference of the two runs. The WHIR paper's server refused the
  automated fetch; the opening costs were taken from SP1's source, and no figure of the paper is used.
- **Open**: Q26 and Q27; how the model commitment is bound in build B (a change to SPEC-0001's claim); item 9's note.

## 7 Dec 2026: decision D-025, build B of Stage 4 first

- D-025 (`plan/DECISIONS.md`), after M14: build B of Stage 4 is built first, and Stage 3 and build A wait as the
  fallback; B's stop rule and its three conditions (batched openings, the model commitment of Q29, a field that holds
  the integer models' values exactly). `plan/ROADMAP.md`: item 9 into Now, narrowed to B; items 12 to 15, B's steps,
  into Next; item 2 to Later. The direction for Q29 in `docs/05-open-questions.md`. Documents only, nothing measured;
  done in a private copy, published later.

## 7 Dec 2026: roadmap item 9, how build B of Stage 4 is built

Item 9 of `plan/ROADMAP.md`, narrowed to build B by D-025, on the branch `item9-build-b-2026-12-08`. Documents and
one script; nothing built, nothing rented, no existing crate or program changed. The note is
`docs/07-stage4-build-b.md`; its figures are `python3 -I model/stage4_b.py`, whose `--check` holds the note to them.
No security claim, and no figure of another system's speed.

- **Done**: the note; `model/stage4_b.py` with its tests (`tests/stage4/`), in the first step of
  `scripts/test-all.sh`; section 10 of `specs/SPEC-0001-claim.md`, "for build B"; the readings in
  `research/evidence/stage4-b-readings.md` (eight provers, seven of them of model inference; seven papers; NVIDIA's
  datasheets of the two cards), each idea taken credited by name in the note, each licence read; Q20 and Q25 to Q29
  updated and Q30 to Q33 added in `docs/05-open-questions.md`.
- **Decided**: Goldilocks, with challenges from its extension of degree 2. Of the three fields it alone holds every
  value of both models as one element (24 of 24 and 16 of 16, against 2 and 2 for KoalaBear), and no integer of
  either specification changes. A signed value is committed as the value plus 2^63 in four cells of 16 bits, each
  with a range lookup, because a quotient and a remainder alone leave room: the modulus is about 2^24 times 2^40.
  One commitment a request and one for the weights, Reed-Solomon at rate 1/2 in columns of 2^24 cells, rows hashed
  with SHA-256 and the tree with Poseidon2, one opening each. Matrix products by Thaler's sumcheck with the results
  never committed; everything else by zero-checks and one lookup argument a block. The model commitment of a claim
  becomes `R`, the root of the weights' commitment. The first slice is milestone M15: product 5 of one block of
  GPT-2 124M to the output of GELU, with fourteen tamper cases.
- **Found**: 3,168,441,344 cells for GPT-2 124M's full request and 5,242,660,864 for Gemma 3 270M's, about 16 a
  product result where M14 took 4. The verifier in the guest: 5.45 x 10^7 and 7.12 x 10^7 PGU (derived from M14's
  unit costs), under 3 x 10^8 with every change tried; the field does not move it. SP1's own part of a request then
  comes to 7.88 s for GPT-2 124M on M12's third machine, where M14's two figures gave 2.6 to 3.7 s (projected). The
  tensor prover's time (projected; assumed work a cell, datasheet rates): 3.49 s for GPT-2 124M on an L40S if the
  card ran at its datasheet rates, which no program does; under 10,000 times serving if the prover reaches about
  1.4 % of them and over 20,000 times below about 0.7 %, on both cards. Over half of that time is the lookup
  arguments, and most of it is memory traffic: the tensor cores stay nearly idle.
- **Incidents**: the script first held a value that is never negative, the sum of squares of Gemma's norm, to the
  limit of a signed one; and first left out the tables' own cells and the embedding's two sumchecks. The draft of
  SPEC-0001's section first hashed `H` and `R` into one commitment; it was brought in line with D-025, where the
  commitment is `R`. ePrint's server refused automated fetches, so its papers were read from Internet Archive
  captures. The H200's datasheet prints its tensor-core rates with sparsity only; half is taken, an inference from
  the H100's whitepaper.
- **Open**: the share of a card's datasheet rates that a prover of this kind reaches (Q26), which the estimate
  rests on and nothing here measured; Q27's alternatives; Q30 to Q33.

## 7 Dec 2026: the integer lanes' rates of build B's estimate, from NVIDIA's table of instruction throughput

`model/stage4_b.py` and the note it checks, `docs/07-stage4-build-b.md`, on the branch `card-rates-2026-12-08`.
Nothing built, nothing measured, no crate or program changed.

- **Why**: the estimate of section 7 took an integer instruction as one of the two operations of a single-precision
  multiply-add, 128 results a clock cycle a multiprocessor for every kind of instruction. NVIDIA's table of
  instruction throughput (CUDA C++ Best Practices Guide 13.5, section 12.1.1, Table 5) gives 128 only to 32-bit
  integer additions; 64 to extended-precision additions, multiplies and multiply-adds, shifts and logical
  operations; 32 to extended-precision multiply-adds; the same for the L40S (compute capability 8.9) and the H200
  (9.0). Read 7 Dec 2026; the rows are quoted in `research/evidence/stage4-b-readings.md`, section 3.
- **Done**: each kind of integer work runs at its own rows (`MIX`, assumptions): a Goldilocks multiplication is 24
  instructions, 2 multiplies, 6 extended-precision multiply-adds and 16 extended-precision additions; SHA-256 is
  the 2,296 operations a block of 64 bytes that FIPS 180-4 counts, where the script had 36 a byte. Each row's
  figure is multiplied by the card's multiprocessors and clock: the L40S 142 at 2,520 MHz (an inference from the
  Ada whitepaper, and a clock derived from the datasheet's single-precision rate, since the datasheet prints none),
  the H200 132 at 1,980 MHz (the H100 SXM5's, an assumption). The script stops if these miss a datasheet's
  single-precision rate by more than 0.5 %. All rates stay asserted.
- **Found** (projected): the time at the peak rates goes from 3.49 to 4.30 s for GPT-2 124M on the L40S, from 5.62
  to 6.92 s for Gemma 3 270M on the L40S, and from 1.37 to 2.48 s for GPT-2 124M on the H200, where the integer
  lanes are now 79 % of it. At the serving run's share the multiples go from 5,726, 5,139 and 6,283 to 6,988, 6,273
  and 10,759 times serving; the share that meets 10,000 times from about 1.4 % to 1.68 %, 1.82 % and 2.63 %. At its
  best the estimate is 2,256 to 4,101 times serving: not over 20,000 times on both cards, so item 9's stop rule does
  not fire. KoalaBear with the same cells now takes 3.48 s against 4.30 s, so it would be the cheaper field only
  with fewer than 1.24 times the cells (1.23 before).
- **Open**: how many instructions a Goldilocks multiplication and SHA-256 take on a card, which `MIX` assumes (Q26);
  roadmap item 13 times them.

## 7 Dec 2026: milestone M15, build B's first slice (roadmap item 12)

On the branch `m15-first-slice-2026-12-08`, on the laptop: 0 GPU-hours, nothing rented, nothing proved with SP1. The
record is `research/runs/M15-exit-test.md`, made at commit `ea93341`; its figures are `python3 -I
model/m15_slice.py` and `python3 -I model/stage4_b.py`. No security claim, and no figure of another system's speed.

- **Built**: `crates/tensor`, the slice's verifier (`no_std`) and its CPU prover, with no dependency on SP1;
  `crates/tensor-guest`, an SP1 program of its own that runs the verifier, with its own key; `crates/tensor-host`,
  the command `tensor` (the slice's data from the integer model, `R` from the weights file, the proofs, the guest in
  SP1's executor, the units, the tamper cases); `scripts/m15-exit-test.sh`; `model/m15_slice.py` with its tests.
  Nothing changed under `crates/guest`, `crates/guest-gemma3`, `crates/model`, `crates/gemma3`, `crates/claim` or
  `crates/check`, and `crates/sp1`'s tests `program` and `gemma3` pass. New crates, each pinned exactly, licences
  read in their `Cargo.toml` on 7 Dec 2026: `rayon` 1.12.0 (MIT OR Apache-2.0), `tokio` 1.54.1 (MIT), `libc` 0.2.191
  (MIT OR Apache-2.0); with `sha2` 0.10.9 and SP1's crates at 6.10.0 as before. No code was copied from another
  system; the ideas are credited by name in the verifier's code, as in the note's section 10.
- **Found**: the exit test passed in 132 s. At 16 and 1,024 positions the proof verifies natively and in the guest,
  `u` equals `crates/model`'s, and `tensor root` gives the `R` of both proofs. The CPU prover took 2.56 s and 21.78 s
  a request, with 5.89 GB resident and 9.54 GB of footprint at 1,024 positions (measured; it predicts no GPU). The
  guest took 2.73 x 10^7 and 3.19 x 10^7 PGU, 1.36 times the prediction from M14's units. The 14 tamper rows, 21
  cases, were each refused for their reason, natively and in the guest. A refused case shows that this change was
  refused, and nothing about changes that were not tried.
- **Stop rule met**: two units of the guest over twice M14's, the multiply-add (2.37 times) and the fold (3.54 times
  the note's price). Why, found before going on: the slice's verifier reduces each product, where M14's inner
  product reduces once at its end; and the note priced a fold at two multiply-adds, where a fold in the extension is
  about six reduced products. Short rows' leaves also cost over twice their price, a whole block of SHA-256 each.
  The guest was not changed. The other stop rules were not met: rows 5 and 6 refused; the full request's gas derived
  again 1.34 x 10^8 and 1.83 x 10^8 PGU, under 3 x 10^8; the estimate at the serving run's share 8,107, 7,243 and
  14,411 times serving, under 20,000 on both cards.
- **`COST` replaced**: the CPU prover's own counts a unit of work (step 4, at 1,024 positions) replace the assumed
  work a cell in `model/stage4_b.py`, and section 7's estimate was run again with them and the integer rates of the
  same day. The shares that meet 10,000 times serving rise from 1.68, 1.82 and 2.63 % to 1.94, 2.08 and 3.72 %. The
  zero-checks do 33.26 multiplications in the extension a cell where 16 were assumed; the witness, the batching and
  the openings do work in the extension that was not counted; SP1's own part doubles, from 7.88 s to 16.97 s for
  GPT-2 124M, with the verifier's gas derived again. What a CPU cannot count stays assumed: the bytes moved (`BYTES`)
  and the instructions on a card (`MIX`).
- **The note changed, and why** (`docs/07-stage4-build-b.md`): the build showed it wrong or unclear in these places,
  and the note now says what was built.
  - Section 8's sizes said "every side padded, as the slice does", but its figures count the places used (the
    script's boxes, which at these shapes waste none). The slice pads the product's 3,072 rows to 4,096 and the
    activations' 768 to 1,024, and commits and looks up every padded place, so its cells and lookups are more than
    predicted. For the same reason `R` has 2^23 elements, not 2^22.
  - Tamper rows 3, 8 and 10 named other checks than the ones that refuse them. Row 3: `R` is in the transcript before
    any challenge, so another `R` fails the first check that uses one, the lookup argument's first round, before any
    opening. Rows 8 and 10: the relations of the clamp and of GELU's branch hold in the field, and the range lookups
    of their cells make them hold over the integers, so those refuse. No real value reaches the clamp, so row 8's
    second case is made on constructed activations.
  - The unit rule named "an element folded" without its unit: M14's is its multiply-add, now said.
  - Section 4 priced a fold at two multiply-adds and counted the lookup arguments by their rounds alone. Section 4
    now derives the gas again from the measured units, the openings as built, and each stage's measured over priced.
  - Section 4 counts the zero-checks one a domain, of degree 6; the slice has one over all its relations, of degree
    5. Left as counted for the full requests, whose norms and softmax were not built (Q36).
  - Section 5 said the script that computes `R` comes with the first slice: it is a command in Rust, `tensor root`,
    because it commits with SP1's own Poseidon2 and no constant of the permutation is written in this repository.
    Its `id` and `R` are a test program's, and `SPEC-0001`'s section 10 says the recorded program's are still open.
  - Section 7: the counts replace `COST`, the table is run again, and the text follows the new figures.
  - `model/stage4_b.py --check` now matches a figure across a line break of the note.
- **Incidents**: `protoc` was not on the path of a plain shell; the builds go through `scripts/env.sh`. The counting
  run first counted the native verification under the witness; it is now a phase of its own. The first round-trip
  test changed a proof by flipping a bit, which the reader's check of an element's range could refuse before the
  check the case was for; it now moves an element by one, kept below the modulus (`synthetic::bump`). Adding the
  units of degree 5 and 6 and of the leaves changed the order of the units' random inputs, and the paths moved by
  under 0.1 % (2,907.8 to 2,908.7 PGU at depth 20). Between the development run and the
  recorded run the prover's peak resident memory at 1,024 positions went from 7.39 GB to 5.89 GB while its footprint
  stayed at 9.54 GB: macOS compresses pages, so the record gives both.
- **Open**: the share of a card's peak rates the prover reaches (Q26), which roadmap item 13 times; the cells cut to
  the file at hand (Q31); the exceptions of a full request (Q33); the two cheaper forms of the guest (Q34); fewer
  lookup instances (Q35); the zero-checks of a full request (Q36). Item 13 should time first a layer of the lookup
  argument, 43.0 % of the estimate at the L40S's peak rates and mostly memory traffic.

## 7 Dec 2026: Q34, two cheaper forms of the slice's verifier, and M15's exit test run again

- **What was done**: the slice's verifier (`crates/tensor/verify`) sums a row's combination in an opening as one
  wide sum a component, reduced once (`field::inner_base`, the form of M14's inner product), and hashes a row's bytes
  with one update of SHA-256 (`sponge::row_sha`). The guest's unit of a multiply-add uses the same sum. A component
  that did not carry, as a sum of one term never does, skips the correction for its carries. The prover did not
  change. Tested: the wide sum against the sum of reduced products, on random terms and on terms that carry at
  almost every product, from 0 to 70,000 terms; the round trip; the guest's units against the native computation.
- **The exit test run again** at commit `62b93d0` (`research/runs/M15-q34-rerun.md`; 151 s; passed). The proofs, `R`
  and the 21 tamper cases are as in M15's record; case 19's line in the verifier's file moved by two. A refused case
  shows that this change was refused, and nothing about changes that were not tried. The guest is a
  new program of 239,264 bytes. The multiply-add measured 55.2 PGU (81.4 in M15), 1.61 times M14's; the leaf of a row
  of 256 elements 28,980.5 (42,687.9); of rows of one and four elements 1,340.3 and 1,388.3 (1,347.1 and 1,461.9).
  The fold kept its form and its 242.6. The slice's guest measured 1.001 and 1.000 times M15's at 16 and 1,024
  positions. At 16 positions, where every row is one element, its openings rose from 21,345,588 to 21,383,895 PGU.
- **Derived again** (`model/stage4_b.py`, which now reads this record beside M15's): the full request's gas is 1.20 x
  10^8 PGU for GPT-2 124M and 1.64 x 10^8 for Gemma 3 270M (1.34 x 10^8 and 1.83 x 10^8 before); SP1's own part
  15.44 s and 20.26 s (16.97 s and 22.43 s); the estimate at the serving run's share of the card's peak rates, which
  is an assumption (projected), 8,049, 7,188 and 14,262 times serving (8,107, 7,243 and 14,411); the shares for
  10,000 times 1.93 %, 2.07 % and 3.65 %. These figures priced a lookup argument by its rounds and were replaced on
  8 Dec 2026 (the entry of that date). The batching stage's
  measured over priced rose from 2.06 to 2.59: its code kept the reduction of each product while its price fell with
  the multiply-add.
- **Found on the way**:
  - The prover's count of additions in the extension moves from run to run, here by at most 5.5 x 10^-6 of itself:
    its parallel sums are combined as the threads split the work. Every other count is equal. `model/stage4_b.py`
    allows that count 10^-5 and refuses any other difference.
  - The first run of the exit test was made before the correction for carries was skipped for a sum that did not
    carry. The program changed after it, so it was not kept; the record is of the second run.
  - What is left of the multiply-add's gap to M14's unit fits the way the two were measured (derived, not measured
    apart). The form is the same and the cycles are close (29.001 a unit here; 151.001 and 123.001 for M14's runs with
    and without the product). The slice's run without the measured thing reads no input, so its unit holds three words
    of input read for the first time an element, and M14's one, since both of its runs build the table. At 10.17 PGU a
    word read for the first time (one row of `MemoryLocal` and two of `Global`, `research/evidence/sp1-findings.md`,
    H16), the two words more are 20.3 of the gap of 20.9 PGU (`model/m15_slice.py`, section 4, which now prints it).
    In M15's record the same 20.3 and 26.8 from the reductions made the gap of 47.1.
- **Documents**: the note's summary and sections 4, 7, 8 and 11; Q25, Q26, Q28 and Q34; `RESULTS.md`; the roadmap;
  `BUILDING.md`, `CLAUDE.md`, `crates/README.md`, `tests/README.md`. The note said each stage's figure was taken "at
  the larger of the slice's two sizes"; the script takes the larger of the two figures, and the note now says so.
  Where the note described M15's verifier in the present tense, it now uses the past.
- **Open** (Q34): a fold with fewer reductions, not tried.

## 7 Dec 2026: the kit of roadmap item 13, timings on a card (not run)

What item 13 needs before a card is rented, built and checked on the laptop. Nothing ran on a card, nothing was
rented, and no time of a card is in this entry.

- **The bench** (`crates/tensor-gpu`, its own workspace, no SP1). `include/zk/` holds the code that both the card and
  the host compile: the field and its extension, SHA-256 over rows, the stand-in permutation of the prover's tests and
  one of the shape of SP1's Poseidon2 (`research/evidence/sp1-findings.md`, H21, read for it; its constants are drawn
  here, none of SP1's), leaves and trees, the encoding, and the rounds and folds of the zero-check, the lookup
  argument, the batching and the openings. `cuda/bench.cu` has the kernels and three modes: `info`, `check` (each
  kernel against the host's code at small sizes, and the 8-bit product exact on sampled entries) and `time` (the
  passes at the sizes of a full request's column, 5 runs after one not counted, and cuBLAS's 8-bit product at both
  models' layer shapes on 1,024 positions).
- **Checked here:** `tests/agree.rs`, 9 tests, holds the host's build of `include/zk/` to the CPU prover of
  `crates/tensor`, bit for bit, for every function the kernels call and for whole passes (a lookup argument of 2^7
  leaves, the zero-check of 2^15 points, the batching, an opening with its trees). clang's syntax check passes on
  `cuda/bench.cu` for compute capabilities 8.9 and 9.0, both sides, with warnings as errors, against declarations
  written here in place of NVIDIA's headers (`cuda/stub/`). Not checked: that nvcc builds it, and that a card gives
  the host's results; `bench check`, the first step on the card, is that check.
- **A review of the card's code** by a second agent, given the code alone, which also ran `bench check` and `bench
  time --quick` in an emulation of the card on the CPU (every block and thread one after another, under the address
  and undefined-behaviour sanitizers). It found no wrong result, race or overflow, and five things to change, all
  changed: the 8-bit product now runs in pieces of at most 65,536 columns (NVIDIA's release notes of CUDA 13.0
  Update 2 list cuBLASLt's 8-bit product as refusing N above that, known issue 5541380, and later notes disagree on
  its fix; read 7 Dec 2026, not reproduced); its exactness was checked only on sums far below 2^24, where a path
  through floats would not show, so its operands are now large and of one sign each; the time of the twiddles held
  allocations, and that of an opening two copies to start again, both now out of the timed region; and the
  transform's kernel declares its bound of 1,024 threads. The emulation, run again after the changes, passes its 29
  checks in both orders of the blocks.
- **The prover:** for those tests `tensor-prove` made two of its loops public functions, `gkr_round` and `zero_round`,
  with the same arithmetic in the same order. The proofs of the slice made again with it, at 16 and 1,024 positions,
  are byte for byte those of M15's exit test run again (SHA-256 `37d8cfc8…` and `8700ea53…`). The guest uses only
  `tensor-verify`; no program changed.
- **The scripts:** `scripts/m16-local.sh` (the checks above and the projection's tests; run in `scripts/test-all.sh`,
  step 3), `scripts/m16-bundle.sh` (with `--with-sp1` the bundle of M5 for SP1's smallest proof, Q28) and
  `scripts/m16-gpu.sh` (on the card: the card refused as M5's set-up refuses one, 15 CPUs chosen as M5's run chooses
  them, the build, `check`, then `time`; with `--with-sp1` M5's set-up and the smallest proof).
- **The projection:** `model/m16_cards.py` replaces each part of `model/stage4_b.py`'s time model by the bench's
  time a unit, measured on the card, times the full request's count of that unit (derived); the forward pass's other
  operations and the lookups' bytes, which the bench does not time, stay as `model/stage4_b.py` takes them, at the
  serving run's share. SP1's part is the card's own smallest proof where one is made, plus the verifier's gas at M12's
  rate. Until there is a record it prints the counts: for GPT-2 124M 3,506,852,864 cells, 3,523,215,360 elements
  committed, 33,554,432 rows of 27 blocks of SHA-256, 3,279,537,152 leaves of lookup arguments (derived).
  `tests/stage4/test_m16_cards.py` holds it to made-up records.
- **The stated cost** (`plan/ROADMAP.md`, item 13): about 0.5 GPU-hours on each card, 1 in all, an estimate from M5's
  set-up (4 min 44 s, measured) and the run on an RTX PRO 6000 (0.347 GPU-hours billed, measured); a cap of 2 would
  leave room for one failed start a card. Not set: the maintainer sets the cap before any rental.
- **Documents:** the roadmap, `BUILDING.md` ("Set up, M16"), `CLAUDE.md`, `crates/README.md`,
  `crates/tensor-gpu/README.md`, `tests/README.md`.

## 8 Dec 2026: a review of the work of 7 Dec 2026, and its fixes

The work of 7 Dec 2026 was reviewed as a whole: decisions D-024 and D-025, milestone M14, the note of roadmap item 9,
milestone M15 with Q34, and the kit of item 13. This entry is what the review changed. Nothing was rented and
nothing was proved with SP1: 0 GPU-hours. Neither recorded program nor its key changed (`crates/sp1`'s tests
`program` and `gemma3` pass), and the slice's verifier and guest did not change: the guest is the file of Q34's
record, with its key. No security claim is made for anything here.

- **The lookup arguments were priced by the wrong count.** The gas of a full request "derived again" took a lookup
  argument's rounds times what the slice's stage had measured over its price, 3.25. The slice's verifier pays for
  each instance of an argument at each layer (four values read, hashed and combined), and the slice has 25 instances
  at both sizes, so that ratio says nothing of how the cost grows. `model/stage4_b.py` now fits the stage as a line
  on the record's two sizes: 1,112.7 PGU a round, 1,987 PGU an instance at a layer, 100,129 PGU an argument (derived;
  the rounds are 18 % and 23 % of the stage), held to the stage's calls of Poseidon2. A full request is derived in
  three forms (projected):

  | Form of the lookup arguments | GPT-2 124M | Gemma 3 270M |
  |---|---|---|
  | One instance an argument, as the note's section 3 counts them. No code has built it | 1.06 x 10^8 PGU, 0.35 of D-024's line | 1.40 x 10^8, 0.47 |
  | The slice's form all through, every side padded | 1.75 x 10^8, 0.58 | 3.12 x 10^8, 1.04 |
  | The slice's verifier on the design's boxes | 3.66 x 10^8, 1.22 | 4.63 x 10^8, 1.54 |

  So the stop rule on the gas is not met in the first form and is met in the other two, for one model or both. D-024's
  rule and D-025 stand as decided: M14 counted an argument by its rounds, and nothing of M14 changed. Which form a
  full request has is Q35. A note under D-025 proposes it as a fourth condition, for the maintainer to take or to
  strike. The estimate takes the first form and prints the other two beside it.
- **Figures replaced** (`python3 -I model/stage4_b.py`; before, and now):

  | Figure | Before | Now |
  |---|---|---|
  | GPT-2 124M's verifier from M14's units (derived) | 5.45 x 10^7 PGU; proof 6.06 MB; SP1's own part 7.88 s | 5.43 x 10^7 PGU; 6.05 MB; 7.85 s. Its sums of squares counted the queries and keys, which have no norm: 751 rounds, now 499 |
  | The gas derived again, GPT-2 124M and Gemma 3 270M (projected) | 1.20 x 10^8 and 1.64 x 10^8 PGU | 1.06 x 10^8 and 1.40 x 10^8 with one instance an argument; the table above for the other forms |
  | SP1's own part with it (projected) | 15.44 s and 20.26 s | 13.81 s and 17.54 s; 21.72 s and 37.09 s every side padded; 43.74 s and 54.21 s with boxes |
  | The share of the peak rates that meets 10,000 times: GPT-2 124M and Gemma 3 270M on the L40S, GPT-2 124M on the H200 | 1.93 %, 2.07 %, 3.65 % | 1.91 %, 2.05 %, 3.58 % |
  | The share that meets 20,000 times | 0.93 %, 1.01 %, 1.68 % | 0.93 %, 1.00 %, 1.66 % |
  | The multiples at the serving run's share, which is an assumption (projected; one request proved alone, on 512 + 512 tokens) | 8,049, 7,188 and 14,262 times | 7,987, 7,118 and 14,102 times; 13,510, 9,111 and 23,660 every side padded; 9,119, 8,057 and 17,031 with boxes |
  | The three shares' range | 2,742 to 39,764 times | 2,672 to 39,604 times |
  | The price of the leaf of a pair | 222.4 PGU, three calls of Poseidon2; measured 0.55 of it | 148.3 PGU, two calls: two elements of the extension are 12 words; measured 0.82 of it |

  With every side padded the prover commits 1.71 times the cells for GPT-2 124M and 1.23 times for Gemma 3 270M, and
  the H200's multiple alone is over 20,000 times. In no form are both cards over it. Gemma 3 270M is Google's model,
  released under the Gemma Terms of Use (https://ai.google.dev/gemma/terms); whoever runs `scripts/m10-setup.sh` is
  bound by them.
- **The stop rule on the guest's units** is read on the units M14 measured. The multiply-add met it in M15, at 2.37
  times, and after Q34 no unit M14 measured is over twice M14's. The fold is 3.54 times a price the note had given
  it, which was wrong; M14 measured no fold, so `model/m15_slice.py` prints it apart and no longer as the rule met.
- **The rule for a signed value** in the note's section 1 is now the script's: the offset is the least power of two
  above the bound, and the next power where four cells would leave less than 2^32 of room. One gadget of Gemma 3
  270M, of bound 2^55 - 2,147,481,600, moves to 2^56. No count changes.
- **The slice's tests.** Fifteen checks of the slice's verifier and of its reader could be removed with every test
  passing, and fifteen of the 21 tamper cases ran only in the exit test. `crates/tensor/prove/tests/checks.rs` makes
  every check fire on a proof of synthetic data, more than 150 named changes, each refused with its message; each of
  the fifteen checks removed alone, in a scratch copy, makes it fail. `crates/tensor-host/tests/tamper.rs` runs the
  21 cases on synthetic data, natively and in the guest, each for its reason. The units' test compares the leaves
  with native values. These show that those changes were refused, and nothing about changes that were not tried.
  `scripts/test-all.sh` runs the exit tests of M14 and M15 in its full form (steps 19 and 20, of 20), and CI runs the
  tests of the slice that need no SP1 toolchain, the note's scripts and the kit's local check.
- **The prover's counts no longer depend on its threads.** Its parallel sums started each part from a zero, so the
  count of additions in the extension moved with the way the threads split the work; they are now joined with no
  zero (`reduce_with`). The proofs are the same bytes. M15's exit test was run a third time at commit `83add04`
  (`research/runs/M15-review-rerun.md`; 203 s; passed): the verifier's side is Q34's record line for line, every
  count of the prover is M15's but the additions in the extension, fewer by at most 1.6 x 10^-4 of themselves, and the
  counts are byte for byte the same at 1, 3 and 14 threads. `model/m15_slice.py` (`after_review`) refuses a third
  record that says otherwise, and the estimate takes its counts from this one.
- **The scripts.** `model/m16_cards.py` accepts a record with the device's line three times, as the bench prints it,
  and refuses 8-bit products of other shapes, times that are not times and rates that are not their counts over
  them. `model/m15_slice.py` holds the guest's stage lines to their size by their calls of Poseidon2. The tests type
  the full request's counts by hand, give each pass a unit time of its own, and assert the multiple and both outcomes
  of the stop rule.
- **What `model/stage4_b.py --check` holds.** It asked only that each of the note's 345 figures stood somewhere in
  the note, so a deciding figure changed in one of its places passed. It now also holds 60 sentences and table rows,
  each written by the script with the words beside its figures, to their places in five documents (the note,
  `RESULTS.md`, `plan/ROADMAP.md`, `plan/DECISIONS.md`, `docs/05-open-questions.md`), and refuses any of the 22
  deciding figures, or of the figures replaced above, outside them. It does not hold that a held sentence is true of
  the code, nor any other document. `tests/stage4/test_stage4_b.py` changes copies of the documents and expects the
  refusal.
- **The kit of roadmap item 13** (nothing of it ran on a card). The rental's bundle packed the whole tree; it now
  packs the files its run reads (`scripts/m16-paths.sh`), and with `--with-sp1` the bundle of M5 without the
  documents, the plan, the records, the scripts under `model/` and the crates of build B. A run of `scripts/m16-gpu.sh`
  that fails where no step names the reason now ends with `M16 GPU STOPPED` as its log's last line, with the results
  packed. `tests/m16/test_scripts.py` rehearses the script with stand-ins for the card's tools, to its last line
  and into `model/m16_cards.py`, and stopped at each step; that shows the script's steps follow one another, and
  nothing about a card. The projection had no control: SP1's smallest proof is now made on the rented L40S too, and
  its time over the 1.606 s of M12's third machine is printed beside the L40S's multiples; the H200's multiple
  divides by an asserted serving time and has none. The stated cost stays about 0.5 GPU-hours a card, 1 in all, an
  estimate; no cap is set. No bundle was made.
- **Documents.** The tamper qualifier where a count of cases is quoted; the Gemma notice in
  `docs/05-open-questions.md` and `plan/DECISIONS.md`; the share of the peak rates called an assumption where a
  multiple is quoted; SP1's own part in the note's section 9; the model commitment as decided in direction by D-025
  (`RESULTS.md`, `docs/02-designs.md`); three rows of the note's tamper table worded as the verifier refuses them;
  what differs between M14's multiply-add and the slice's; what the native verification's counts leave out (812
  blocks of SHA-256 against the guest's 818 calls); one closing sentence for D-024 and D-025; long lines wrapped. The
  two records of M15 keep their headings, tables and transcripts, with a dated note each.
- **Not changed.** `crates/tensor/verify` and `crates/tensor-guest`, comments and long lines included: a moved line
  changes the slice's guest program and the lines its tamper cases record. So the comment of
  `crates/tensor/verify/src/count.rs` still says "every multiplication and addition", where a third, a half and a
  negation are not counted; the note's section 8 says so.
- **Open, for the maintainer:** whether Q35 becomes a fourth condition of D-025; whether Q35 is tried before item
  13's rental, since it needs no card; the cap of item 13.

## 8 Dec 2026: milestone M16, build B's passes timed on two cards (roadmap item 13)

The kit of item 13 ran once on one rented L40S and once on one rented H200, on 7 Dec 2026 between 20:38 and 20:59
UTC, from commit `2cfe47c` (the review's pull request, before it was merged). The record is
`research/runs/M16-cards.md`; the figures are those of `python3 -I model/m16_cards.py`. The maintainer set the cap at
2 GPU-hours before the rental; the run used 0.576 (derived from the record). Neither recorded program changed. No
security claim is made for anything here.

- **On the cards (measured).** On each, nvcc 12.9 built the bench at the first attempt, and its 29 checks passed
  before any time was taken; `bench time` took 7 s and 8 s. The 8-bit product at GPT-2 124M's layer shapes ran at
  no less than 98.30 x 10^12 multiply-accumulates a second on the L40S and 103.00 x 10^12 on the H200, exact. SP1's
  smallest compressed proof took 1.788 s on the L40S, 1.113 times the 1.606 s of M12's third machine (the control),
  and 2.669 s on the H200 (Q28); both verified, and M5's set-up found both recorded programs and keys identical.
- **The projection (projected).** GPT-2 124M's full request: the tensor proof 15.57 s on the L40S and 13.33 s on the
  H200, SP1's own part 13.99 s and 14.87 s, in all 29.56 s and 28.20 s; 1,117 and 2,760 times serving with one
  instance a lookup argument, which no code has built; 1,834 and 4,461 times with every side padded; 2,248 and 5,689
  times with boxes. Gemma 3 270M on the L40S: 1,047, 1,681 and 1,985 times. The work the bench does not time, the
  witness's other operations and the lookups' bytes, stays at the serving run's share, an assumption and not a
  bound: 5.750 s of the L40S's tensor proof and 6.394 s of the H200's. B's stop rule (D-025) is not met.
- **What it changes.** For the same counts, item 9's estimate at the serving run's share gave the tensor proof 198 s
  and 130 s, and 7,987 and 14,102 times serving (`model/stage4_b.py`; projected). SP1's own part is now about half of
  each total, so Q35 weighs on the multiple as much as the passes. No full request was proved: the passes ran one at
  a time, on synthetic input, once on each card.
- **How it went.** The host of the first L40S machine went offline while the bundle was being copied to it, before
  anything ran; that machine was released and a second L40S rented. The H200 was rented once the L40S's checks had
  passed; copying the bundle to it took 648 s, during which its card waited. The three machines were held 0.100,
  0.142 and 0.335 hours (derived from their creation and release on the laptop's clock; the billed figures were not
  read).
- **Changed with the record.** `model/m16_cards.py` derives the GPU-hours from the record's `MACHINE` lines, and a
  test holds it; `scripts/m16-paths.sh` leaves `tests/m16` out of M5's part of the bundle, since no step on a card
  reads it (the run's bundle held it).
- **Documents.** The roadmap (item 13 done, M16 in its list, and the README's "Next" column with it), `RESULTS.md`,
  the note's summary and its sections 4, 7, 9 and 11, Q26, Q28 and Q35, `BUILDING.md`, `CLAUDE.md`,
  `crates/README.md` and `crates/tensor-gpu/README.md`.
- **Open, for the maintainer:** item 14's exit test, stop rule and cap; whether Q35 becomes a fourth condition of
  D-025, and whether it is tried before item 14; what the README's table of stages says of stage 4, which
  `model/public.py` and `model/figures.py` hold at "not estimated yet".

## 8 Dec 2026: the syntax check of item 13's kit, on CI's Linux

Since the review's pull request (#10), CI runs `scripts/m16-local.sh`; #10's own runs stayed queued during an outage
of GitHub's CI, so its first runs were those of #11 and of `main` after #10's merge. Both failed at its step 2,
clang's syntax check of `crates/tensor-gpu/cuda/bench.cu`: with clang 18 and GCC 14's library on ubuntu-24.04,
`<algorithm>` includes clang's wrapper of `<new>`, which calls `::malloc` and `::free` before `bench.cu` includes
`<cstdlib>`. clang's CUDA runtime wrapper, which `-nocudainc` leaves out, declares both for both sides before any
other header; the stub in its place (`crates/tensor-gpu/cuda/stub/zk_cuda_stub.h`) now declares them as that wrapper
does. On the laptop (Apple clang 17, libc++) the check passed before and passes after, and a test file that includes
`<new>` first and uses `new` in a kernel fails with the old stub and passes with the new one. Nothing of the bench
changed: the stub is not in the rental's bundle, and on a card `bench.cu` is built by nvcc with NVIDIA's headers, as
in M16.

## 8 Dec 2026: Q35, the slice's lookup argument as one tree; the maintainer's decisions on items 14 and 15

**The maintainer's decisions**, the same day, before the work. Q35 first, in at most two working days: if it works,
item 14 builds its form; if not, item 14 builds the better of the slice's two forms (every side padded; boxes) and
says why. Items 14 and 15 are of GPT-2 124M only: nothing of Gemma 3 270M is built, rented for or measured in them,
and its program does not change. D-024's line does not stop items 14 and 15: the verifier's gas is recorded with the
form of its lookup arguments, and the fourth condition proposed under D-025 earlier that day is not taken. Items 14 and
15 together have a cap of 10 GPU-hours; a local run of up to 4 hours needs no further decision. They are recorded
under D-025 (`plan/DECISIONS.md`) and in the roadmap: items 14 and 15 move into Now, and the README's "Next" column
names GPT-2 124M's full request first and Gemma 3 270M's after it.

- **What was built** (commits `ab93b73` and `1bc3644`). The slice's verifier (`crates/tensor/verify`) checks one
  tree of fractions over its 25 sets of leaves, where it checked 25 trees. `lookup_layout` places them as a
  commitment's segments are placed, longest first, each at a place that is a multiple of its length, and pads the
  vector to a power of two with leaves of numerator 0 and denominator 1. A lookup into a table and that table's rows
  carry its tag, the table's number times a challenge ε drawn after γ and δ, so that a tuple of one table does not
  stand in for one of another. The root's numerator must be 0 and its denominator other than 0; at the leaves the
  sum over the segments, each value times the factor of its place, plus the padding's share, must be what the last
  layer left. Domain `U`'s segments are read without their tags, so the zero-check is unchanged. The batching
  computes the factors over the high variables of its point once for all its claims (`eq_high`). The prover makes
  the same tree; the proof's format has version 2. `crates/tensor/prove/tests/checks.rs` makes each new check fire,
  and `crates/tensor-host/src/tamper.rs` expects the root's message for the nine cases that change a lookup or a
  count.
- **The exit test run again** (`research/runs/M15-q35-rerun.md`; 193 s on the laptop; 0 GPU-hours). It passed, and
  the 21 tamper cases were refused. The guest's lookup stage measured 0.53 times what it did after Q34 at both
  sizes, its batching 0.82 times, the whole guest 0.983 and 0.981 times; the proofs are 12,928 and 17,856 bytes
  smaller. The guest is a new program, a test program and never a recorded one; neither recorded program changed.
- **The prediction against the measurement.** The line of the 25 instances (1,987 PGU an instance-layer, 100,129
  PGU fixed) predicted the tree at 375,520 and 513,413 PGU; it measured 1.18 times that at both sizes. That line
  spread over the instances the work each layer does once, its two challenges and the equality polynomial of its
  point. *Decided:* a full request's lookup arguments in the form of one tree are priced with the tree's own line,
  6,646 PGU a layer and 69,882 PGU fixed; the slice's two earlier forms keep the line of the 25 instances, which is
  how their code ran (`model/stage4_b.py`, `print_rederived`).
- **Decided: a full request's segments.** The slice's tree has 25 segments, and their work at the leaves is in the
  line's fixed part; a full request's trees have a segment for each lookup column of each box, 6,766 for GPT-2 124M
  and 8,471 for Gemma 3 270M. Each segment beyond 25 an argument is priced at three of M15's folds
  (`SEGMENT_FOLDS`): two products at the leaves and its share of the high variables' factors. An assumption: it is
  4.4 % of GPT-2 124M's gas and 4.1 % of Gemma 3 270M's (`python3 -I model/stage4_b.py`), and item 14's verifier
  measures it.
- **Decided: the prover's counts.** Section 7's estimate takes the prover's counts a unit of work from the run after
  Q35 (`M15.per_unit` of that record), the prover as it now is. Its lookup argument makes 38.78 products and 57.50
  additions in the extension a leaf, where the 25 instances made 29.87 and 42.21: it computes the leaves left over,
  and its table of the equality polynomial spans each whole layer. The estimate is the worse for it. A prover that
  skips the padding is left open under Q35; it changes the prover's work and not the verifier's.
- **Decided: how the record is held** (`model/m15_slice.py`, `after_q35`). The prover's counts outside the lookup
  argument and the native verification are exactly those of the run after the review, but for one more call of
  Poseidon2 in the commitment of the request, for ε (`Q35_CHALLENGES`); the data, the roots and the tamper rows are
  those of the record after Q34. Each unit may move by 0.5 % of itself (`UNIT_DRIFT`): their code did not change,
  but the program around it did, and the rounds measured 0.06 to 0.33 % more (a round of degree 2 779.251 PGU,
  where it was 776.676); the paths, leaves, fold and multiply-add measured what they did. The scripts' tests hold
  each of these rules (`tests/stage4/test_stage4_b.py`, `Third` and `Current`).
- **What moved** (projected; `python3 -I model/stage4_b.py`, `python3 -I model/m16_cards.py`). The verifier's gas
  for a full request with one instance an argument: 1.05 x 10^8 PGU for GPT-2 124M and 1.40 x 10^8 for Gemma 3 270M,
  where the line of the 25 instances had given 1.06 x 10^8 and 1.40 x 10^8 earlier that day. The slice's two earlier
  forms: 0.57 and 1.20 of D-024's line for GPT-2 124M, 1.01 and 1.51 for Gemma 3 270M (were 0.58 and 1.22, 1.04 and
  1.54). Section 7, at the serving run's share: 8,246, 7,359 and 15,021 times (were 7,987, 7,118 and 14,102); the
  goal needs 1.98 %, 2.13 % and 3.84 % of the peak rates (were 1.91 %, 2.05 % and 3.58 %). M16's projection: 1,114
  and 2,752 times for GPT-2 124M on the L40S and the H200, where M16's record gives 1,117 and 2,760; the record keeps
  its figures, and the documents give both.
- **Documents.** The note (its summary, sections 1, 4, 7, 8, 9 and 11), `RESULTS.md`, Q25, Q26, Q28 and Q35, the
  roadmap, D-025, the README's "Next" column, `CLAUDE.md` (the rule on quoting the gas, and the list of records),
  `BUILDING.md` and `crates/README.md`. `scripts/test-all.sh` and CI run `model/m15_slice.py` on the new record.
- **Open:** a prover that skips the padding; the work of a full request's segments, priced by an assumption; a
  tamper case of a lookup into one table paid by a row of another, which is what the tags are for and which no case
  tried. No security claim: nothing here says that the tags or the tree are sound.

## 8 Dec 2026: the plan of roadmap items 14 and 15, GPT-2 124M's full request with build B

The plan the maintainer asked for before items 14 and 15 are built (0 GPU-hours): section 12 of
`docs/07-stage4-build-b.md`, its figures from a new script, `python3 -I model/item14_plan.py` (derived and projected;
`--check` holds the section to it; `tests/stage4/test_item14_plan.py`), and the roadmap's items 14 and 15.

- **Decided: five milestones.** M17, one block of GPT-2 124M on the laptop; M18, the whole model on the request of
  16 + 16 tokens, with boxes (Q32), `R` of the whole weights file (Q29) and the claim of build B (`SPEC-0001`, section
  10); M19, the full request of 512 + 512 tokens on the laptop's CPU; M20, the same on one L40S with the prover's
  passes on the card and SP1's proof of the guest's run; M21, item 15 on one H200 with the prover bound to 15 CPUs.
  Why this order: each step adds one kind of risk to a thing already verified. A block has every kind of operation
  the slice lacks (norms, attention, softmax, the residuals); the rest of the model, the claim and `R` are smaller
  and need the block; memory is the full request's alone; the cards come last, so that no card waits on a bug the
  laptop could have found.
- **Decided: the proof names the piece of a lookup argument.** Section 3 fixed it at 2^28 lookups for one format on
  both cards. The laptop's 25.8 GB (measured) does not hold an argument of 2^28 beside the cells at the note's
  allowance of 96 bytes a lookup and its reserve of 4 GB (derived); 2^26 is the largest it holds. Fixing 2^26 on every
  machine would raise the cards' gas by 1.28 times and move every deciding figure of the note; naming the piece in
  the proof keeps the cards at 2^28 and the note's figures, and one guest program verifies the proofs of all three
  machines. The laptop's proof costs the guest 1.35 x 10^8 PGU (projected) and enters no multiple of serving. No
  recorded decision fixed the piece; section 3 now says that the proof names it.
- **Decided: the claim of build B is written in the tensor workspace**, not in `crates/claim`, which both recorded
  programs build from: the maintainer asked for a way that leaves those crates unchanged. It is the encoding of
  `SPEC-0001`, section 9, with version 3, a new mode and `R`; a test holds its bytes to those `crates/claim` writes,
  field by field. If that cannot be done, the work stops for the maintainer.
- **Memory** (derived). The slice's prover holds the whole proof at once: at its bytes a cell (148, from the
  footprint of the run after Q35), a full request would hold 521 GB. The prover of M19 holds the cells (7.01 GB),
  SHA-256's state of each row while the columns are hashed one at a time (3.22 GB), the two Merkle trees (2.15 GB
  each), and one lookup argument at a time; the largest phase, an argument of 2^26 lookups, 17.8 GB of the 21.8 GB
  the laptop leaves beside the reserve. The allowance a lookup is an assumption, which M19 measures.
- **Projected:** the laptop's proof of a full request, 17 minutes (each phase of the slice's run at 1,024 positions
  after Q35 times its count's growth), under the 4 hours a local run may take; the card runs, 1.29 GPU-hours on the
  L40S and 1.87 on the H200, 3.2 of the cap of 10, each M16's hours on that card plus the laptop's 17 minutes as an
  allowance for the proof, three attempts each (assumptions).
- **Stop rules** beside B's: a reply that differs from today's (no card until the cause is found); a value the design
  does not allow; a laptop that cannot prove the full request without swapping even with pieces of 2^20; a card whose
  passes do not give the CPU prover's proof after one fix there; and the maintainer's own (the cap, the recorded
  programs).
- **Documents.** The note (section 3's last sentence, section 12), the roadmap's items 14 and 15, Q29, Q32 and Q36,
  `BUILDING.md`; `scripts/test-all.sh` and CI run the script's check and its tests.

## 8 Dec 2026: milestone M17, one block of GPT-2 124M with build B (roadmap item 14)

Block 0 of GPT-2 124M, with every operation of `SPEC-0003` that a block has, proved with build B on the laptop's CPU
at 16 and 128 positions of `tests/requests/gpt2-512x512.txt`, and verified natively and in SP1's executor by a guest of
its own (`crates/tensor-full-guest`). 0 GPU-hours. Record: `research/runs/M17-block.md`; figures:
`python3 -I model/m17_block.py` (`tests/stage4/test_m17_block.py`). The exit test passed in 232 s: at both sizes the
block's outputs are `crates/model`'s, the proof is accepted natively and in the guest, the machine swapped out no
page, and the 28 tamper cases were refused, each for its reason (which shows that those changes were refused, and
nothing about others). Neither recorded program changed, nor the slice's guest program.

- **Built.** `crates/tensor/full` (the block as 18 domains, 8 matrix products and 5 tables, its relations written once
  for the prover and the verifier; the verifier in seven stages, on the slice's field, transcript, sumchecks, tree
  layout, batching and openings, which did not change), `crates/tensor/full-prove` (the witness from `crates/model`'s
  primitives, checked against its forward pass; the prover; the tamper cases), `crates/tensor-full-guest`, six
  commands `tensor block-*`, and `scripts/m17-exit-test.sh`, run by `scripts/test-all.sh` as step 21.
- **Decided: every side padded** to a power of two, with zero weights in the padding, and boxes (Q32) left to M18.
  Why: for one block, boxes save the prover cells and cost the verifier claims; what M17 has to show is that the
  relations of every operation hold, which padding shows as well, with simpler indices.
- **Decided: a row's values are domains of their own** (the rows of each LayerNorm, of each Quantise, of the scores
  and of the heads). Why: their relations hold once a row, over sums of the row's elements, and every element of
  the row reads them. With the block's input and the exceptions, and the queries, keys and values one by one, that
  makes 18 domains, where section 4 of the note counts 10 a block.
- **Decided: one zero-check a domain** (Q36), its relations and the two terms of each of its lookups joined by the
  powers of one challenge, as section 4 counts them. The domains' degrees are 2 to 6.
- **Decided: shifts of Quantise up to 29.** `SPEC-0003` caps them at 30; a valid file of GPT-2 124M's sizes needs at
  most 28, after a LayerNorm whose gains and biases may be any int32 (derived: a new section 6 of
  `model/item14_plan.py`, which fails if the design's cap is below that or not below `SPEC-0003`'s; the note, section
  12). So the cap never acts, and Quantise's relations need not express it. Gemma 3 270M is not planned here.
- **Decided: the witness's tamper cases** are made with the prover's own checks off, and the counts of the tables'
  rows rebuilt from what is committed (`recount`), so that the change is the only thing wrong. The prover reports
  what its check of the witness found (at most eight findings), which shows that each change was made: case 25, a
  cell of 2^16 or more with the value unchanged, is found only by its range lookup.
- **Found (Q36).** The zero-checks measured 3.55 and 3.15 times section 4's price at 16 and 128 positions. Their
  rounds cost 1.03 times the price; the rest, 71 % and 67 % of the measured gas, is reading each domain's values at
  the point and evaluating its relations and lookups there, which the price leaves out (derived).
- **Decided: Q36's ratio is not applied to the note's figures.** Why: it is one block, at two sizes; the ratio fell
  from 3.55 to 3.15 as the positions grew, since the rest is about the same a domain while the rounds grow; a full
  request has domains a block does not (the embedding, the head) and boxes; and M19 measures a full request's
  verifier in the guest. At 3.15 times, the verifier's gas derived again for GPT-2 124M (one tree a lookup argument,
  pieces of 2^28) would be 1.16 times as much (projected, `model/m17_block.py`, its section 7), and the same amount
  would be added in the slice's two earlier forms. That changes no decision of the plan: item 14's order, its stop
  rules and the cap do not depend on it, and D-024's line does not stop items 14 and 15 (the maintainer, 8 Dec 2026).
- **Found: the laptop's memory.** 128 positions is the largest this prover proves on the laptop with no swap-out: at
  256 positions, run once outside the exit test, its footprint peaked at 11.48 GB and the machine swapped out
  1.22 GB. With the other programs the laptop was running, the prover had less than 11.48 GB, where the plan's
  section 12 takes 21.8 GB (the memory less a reserve of 4 GB). So M19's prover holds only what each phase needs and
  fits what the laptop leaves free, read before its run; the note's section 12 now says so. The plan's stop rule
  stands: if the laptop cannot prove the full request without swapping even with pieces of 2^20, the work stops.
- **Documents.** The record; `RESULTS.md` (M17's section and row); the roadmap (item 14's progress, the list of
  milestones done); Q36; the note (section 11's row of Q36; section 12: the shift of Quantise, and the memory);
  `BUILDING.md`, `crates/README.md`, `CLAUDE.md`, `scripts/test-all.sh` and CI.

## 8 Dec 2026: milestone M18, a whole request of GPT-2 124M with build B (roadmap item 14)

GPT-2 124M's request `tests/requests/gpt2-16x16.txt`, 16 + 16 tokens, with every operation of `SPEC-0003` from the
embedding to the arg-max, proved with build B on the laptop's CPU at pieces of 2^24 and 2^26, and verified natively and
in SP1's executor by a guest of its own (`crates/tensor-model-guest`), whose public values begin with the claim of
`SPEC-0001`, section 10. 0 GPU-hours. Record: `research/runs/M18-model.md`; figures: `python3 -I model/m18_model.py`
(`tests/stage4/test_m18_model.py`). The exit test passed in 1,202 s, at commit `6e53dfc`: at both pieces the
witness's residual stream and logits are `crates/model`'s at every position, the reply is the request file's, the
proof is accepted natively and in the guest for the `R` that `tensor model-root` computes from the weights file, and
the machine swapped out no page; the 45 tamper cases were refused, each for its reason (which shows that those changes
were refused, and nothing about others). Neither recorded program changed, nor the slice's or the block's guest
program, nor `crates/claim`.

- **Built.** `crates/tensor/model` (GPT-2 from a weights file's nine sizes as 198 domains and 102 matrix products, a
  block's relations `crates/tensor/full`'s unchanged, the embedding's and the logits' with the arg-max new; boxes;
  `R` of the whole file; the verifier in seven stages on the slice's field, transcript, sumchecks, batching and
  openings, which did not change; build B's claim), `crates/tensor/model-prove` (the witness from `crates/model`'s
  primitives, checked against its forward pass; the prover; the tamper cases), `crates/tensor-model-guest`, six
  commands `tensor model-*`, and `scripts/m18-exit-test.sh`, run by `scripts/test-all.sh` as step 22.
- **Decided: the statement is built from the weights file's nine sizes**, not from GPT-2 124M's constants. Why: the
  tests run the same code on the synthetic models of `tests/fixtures/`, and synth-b's `n_embd` of 24, `d_mlp` of 40
  and vocabulary of 48 are cut into boxes as GPT-2's 768, 3,072 and 50,257 are, so the tests reach the boxes. The
  guest reads the sizes with the claim and commits them after it and `C`: section 5 of the note has the identifier
  fixed by the program, and here it is fixed by the program and the sizes in the public values, which whoever reads a
  proof of GPT-2 124M checks to be GPT-2's. A recorded program of build B may fix them, one program a model. Section
  12 of the note says so.
- **Decided: the public values are the claim's bytes, then `C`, then the nine sizes.** Why: the exit test asks that
  they begin with the claim, byte for byte; `C`, the root of the request's commitment, says which proof was verified,
  as M17's guest committed it.
- **Decided: two pieces, 2^24 and 2^26.** Why: 2^26 is the laptop's piece in the plan (the note, section 12), which
  at 16 + 16 tokens makes two arguments; 2^24 makes five, so the exit test shows the arguments' sums adding up over
  more than two trees. The tamper cases run at 2^24.
- **Decided: no codeword is held between the commitments and the openings.** The trees of `R` and of the request are
  kept without their codewords, each opening encodes its columns again, and the batching runs in two passes. Why: the
  codewords are twice the columns (rate 1/2), and the plan's section 12 already has the full request's prover hold no
  codeword whole; doing so in M18 is a first step of M19's prover. The price is time in the two openings (their
  phases in the record).
- **Decided: the witness's tamper cases change values where the residual is not clamped.** Why: where a residual is
  clamped, its exception follows its input, so a changed input there changes an exception the table of exceptions no
  longer holds, and the lookup argument refuses the change before the check the case aims at. The cases pick an index
  whose next residual is not clamped. Found while writing them: the first choice of the case "residual" was refused
  by the lookup argument for that reason.
- **Found: the guest's stage "claim" is 27 % of its gas** (derived, at both pieces): 48,318,533 PGU (measured) for
  reading the claim and building GPT-2's statement from the sizes, with the statement's own check (`Circuit::check`);
  natively the building takes 2.1 to 2.5 ms (measured, the record). The check stays: it holds the statement the guest
  builds to the rules the verifier relies on (each box of a column over each of its variables once, the indicator of a
  domain's boxes a product of factors over disjoint variables, each input over its domain's variables, each product an
  input of its domain once, the operands of the sizes their slots give). A cheaper construction, one block's domains
  built once for the twelve, is left to M19 if its gas matters there.
- **Found: what M19 must change** (derived by `tensor model-sizes`, from the statement as built). A lookup's leaves in
  its argument's tree cover every index of its domain's padded side, a leaf (0, 1) outside the boxes. At 512 + 512
  tokens that makes 5,291,232,453 leaves, where section 3 of the note counts 3,262,477,312 lookups, and the logits'
  domain alone has 335,544,320, more than the 2^28 an argument takes, so no piece holds the model. The request is
  3,524,378,227 elements in 211 columns of 2^24, where section 2 counts 3,506,852,864 cells in 210. So the plan's
  arguments (53 at 2^26 on the laptop, 14 at 2^28 on the cards) and the gas derived from them stand until M19 derives
  them again from the statement it proves; M19 lays a lookup's leaves box by box, as section 3 counts them, or cuts a
  domain across arguments, and holds the request's columns one phase at a time. The note's section 12 says so.
- **Documents.** The record; `RESULTS.md` (M18's section and row); the roadmap (item 14's progress, the list of
  milestones done); Q29 and Q32; the note (sections 11 and 12); `BUILDING.md`, `crates/README.md`, `CLAUDE.md`,
  `scripts/test-all.sh` and CI.

## 8 Dec 2026: milestone M19, GPT-2 124M's full request with build B on the laptop's CPU (roadmap item 14)

GPT-2 124M's full request `tests/requests/gpt2-512x512.txt`, 512 + 512 tokens, with every operation of `SPEC-0003`,
proved with build B on the laptop's CPU at a piece of 2^25, and verified natively and in SP1's executor by the
guest of M18 as M19 changed it; beside it, M18's request of 16 + 16 tokens at a piece of 2^22, where the logits'
lookups are cut across arguments, and the tamper cases there. 0 GPU-hours. Record: `research/runs/M19-full.md`;
figures: `python3 -I model/m19_full.py` (`tests/stage4/test_m19_full.py`). The exit test passed in its seventh
run, on the laptop restarted with its other programs closed (exit code 0, 3,284 s; the record has its transcript,
and the six runs before it are below).

- **Built.** In `crates/tensor/model`: a domain whose lookups are more than a piece holds cut across lookup
  arguments (`Arg::looks`, `others`, `held_home`, `reads`, `Reads`, `Claims::domain_cut`), and the tables' sides in an
  argument of their own when the piece is below them; the proof's format has version 5. In
  `crates/tensor/model-prove`: the request's cells and the products' outputs in files mapped into memory
  (`store.rs`); the commitment and the openings a group of eight columns at a time (`commit.rs`, the trait
  `Columns`); the batching's first rounds streamed column by column while the vectors are above 2^26 (`HOLD`); the
  zero-checks' inputs in the base field until their first fold; the last layer of a lookup argument's tree split in
  place; two tamper cases on a cut domain, 47 in all. `tensor model-prove` takes a folder for the mapped files.
  `scripts/m19-exit-test.sh` is step 22 of `scripts/test-all.sh` in place of `scripts/m18-exit-test.sh`.
- **Decided: a domain whose lookups are more than a piece holds is cut across lookup arguments, each lookup whole in
  one argument.** Why: at 512 + 512 tokens the logits' domain alone has 335,544,320 leaves, more than the 2^28 an
  argument takes, so no piece held the model (M18's finding). M18's record left two ways open: lay a lookup's
  leaves box by box, as section 3 of the note counts them, or cut a domain. Laying by boxes changes the leaves of
  every argument and the code that writes and checks them in the prover and the verifier, and every layout M18
  proved; cutting changes nothing for a domain that fits a piece, so every layout that held before holds still, and
  costs one more sumcheck for each further argument a domain's lookups reach. The domain's zero-check runs in the
  argument that holds its first lookup; each further argument has a sumcheck of the lookups it holds, at its own
  point. The proof gains those sumchecks: version 5.
- **Decided: a cut domain's further sumcheck gives the values of the inputs its lookups read, and never a product's
  output.** Why: at 512 + 512 tokens and a piece of 2^25, 2,963 values against 16,983 if it gave every input
  but a product's output (counted by the prover on its statement); each value is a claim the batching opens. Which
  inputs a lookup reads is found from the relations themselves (`circuit::reads`: each input changed in turn at fixed
  values, and the leaves that move), the same in the prover and the verifier, once a kind of domain. A read missed
  would make an honest proof fail, the verifier taking the value as zero; the tests prove honest requests of the
  synthetic models at pieces that cut domains of every kind they have. A product's output is never one: the verifier
  refuses a statement whose cut lookups read one (`CUT_Y_MSG`), and a test holds GPT-2's statement to it.
- **Decided: the case "cut" changes the value that a range lookup of a cut domain reads alone.** Why: it must be
  refused by the check it aims at, the leaves of a further argument at its point. Its first form changed the first
  value a cut sumcheck gave, of an input its lookups did not read, which the next zero-check refused instead; that
  led to the read-sets above. Its second changed a value the lookup of the exceptions reads, which need not move the
  leaves at an honest witness. A range lookup that reads one input moves its leaf with any change of that input.
- **Decided: the tables' sides take an argument of their own when the piece is below them.** Why: the sides are
  of a fixed size, more than 2^18 leaves and less than 2^19, and before M19 the smallest piece had to hold them, so
  the synthetic models' smallest piece cut no domain. Now the smallest piece is the largest lookup's leaves, and the
  tests at it cut domains, so CI runs the cuts. A layout that was valid before is unchanged.
- **Decided: the request's cells and the products' outputs are held in files mapped into memory.** Why: the prover
  holds an element as a word of 8 bytes, so the request's cells, 3,524,378,227 elements, and the products' outputs
  take 31.4 GB (derived, `model/m19_full.py`), more than the laptop's 25.8 GB; the plan's 7.01 GB held the cells at
  2 bytes. The pages of a file mapped shared are written back to the file
  and never to swap, so the machine holds what the phase at hand reads; the file is removed as soon as it is mapped,
  and nothing is left on disk when the prover ends. The plan's section 12 named this way ("the cells held on disk")
  if the laptop could not hold the request otherwise. `/usr/bin/time -l`'s footprint does not count these pages; its
  resident memory does.
- **Decided: the full request's piece is 2^25, the smallest that holds it, where the plan named 2^26 for the
  laptop.** Why: the exit test's first run, at 2^26, swapped out 8 pages over the full request (the machine's
  swap-outs before and after it, measured), and the exit test allows none. A lookup argument's tree is held in
  memory, and at 2^25 the largest is half as large. A piece must hold a lookup whole, and the logits' lookups have
  2^25 leaves each, so no smaller piece holds the request.
- **Decided: the witness writes the mapped files back after the embedding, after each block and after the head,
  and gives their pages back; the prover gives the request's pages back between its phases** (`Flush` and
  `Store::release` in `crates/tensor/model-prove/src/store.rs`: `msync` with `MS_SYNC | MS_INVALIDATE`). Why: the
  exit test's fourth run swapped out 4,045 pages (66 MB) in the first 20 s of the full request, with nothing else of
  this work running. The machine's free pages ran out in about 15 s, and its compressor grew by 1.2 GB in the next
  10 s (its swap-outs, free pages and compressor, sampled every 10 s beside the run). The witness, its rows in
  parallel, wrote the files faster than the kernel wrote changed pages of a file back, and the kernel made room by
  compressing other processes' memory and swapping some of it out. Written back as it goes, the witness waits for
  the disk; the pages it gives back are free at once, and a later read of them reads the file. A proof made with the
  mapped store is still the one made in memory (the test `a_mapped_store_and_a_streamed_batching_give_the_same_proof`).
  The second and third runs at 2^25 were stopped when the machine swapped while other commands ran beside them (a
  script of this repository in the second; queries of GitHub and of the rental provider's interface in the third);
  since then nothing else of this work runs beside an exit test. The criterion counts the whole machine's
  swap-outs, so another program's use of memory during a run fails it too.
- **Decided: the commitment hashes each row eight columns at a time**, carrying its SHA-256 state from group to
  group: eight elements of 8 bytes are one block of SHA-256, so the digest is the one of the whole row (a test
  checks it at 1 to 32 columns), and no codeword is held whole (56.4 GB at 512 + 512 tokens, the plan's section 12).
- **Decided: the batching streams its rounds column by column while its vectors are above 2^26 elements**, then
  holds the folded vectors. Why: a vector of the request's 2^32 elements in the extension would be 69 GB; at 2^26 it
  is 1.07 GB. A streamed round reads the columns again.
- **Decided: a zero-check's inputs stay in the base field until their first fold**, borrowed from the store where
  the layout allows it: half the bytes of the extension, and no copy.
- **Decided: the prover gives back the pages of each column it reads, in the commitment, the batching and the
  openings, and, in the zero-checks and the witness's counts, the pages of each domain's values once the domain is
  done** (`Store::give_back`, called by `Segments::col`; `Store::release`). Why: the exit test's fifth run, with the
  write-back above, swapped out no page in the witness, but 45,612 pages (747 MB) in the proof: 34,776 at the end of
  the batching (the 10 s samples of 13:28:50 and 13:29:00), 1,400 more as the batching ended, 5,856 and 3,580 in
  the opening of the request (measured; the machine's swap-outs, its free pages and the memory its compressor
  occupied, sampled every 10 s beside the run). Each burst came when the compressor's memory passed about 786,000
  pages of 16 KB, half the laptop's 24 GiB. It had grown from 290,836 pages when the full request began, and it fell
  from 778,212 to 440,263 in the 20 s in which the prover ended, so much of what it held was the prover's own. The
  passes over the columns read the mapped files, 28 GB, once or several times a phase, and the pages they read
  stayed until the phase ended; the kernel made room by compressing memory rather than dropping those pages. Given
  back once read, a column's pages are free at once, and a later pass reads the file again, as it mostly did
  already: the files are more than the machine holds.
  `msync` takes pages whole, so the parts of a column are merged into runs of pages first; a test reads a mapped
  store's values again after their pages went back, before and after the file was written back.
- **Decided, then replaced the same day: the batching and the openings read the columns in the order reversed at
  each pass.** Why: in a trial of the full request the batching's streamed rounds read the mapped files from the disk
  at about 450 MB/s with the CPU mostly idle, each pass reading every column; a pass that starts where the last one
  ended reads first what the machine still holds in memory. **Replaced** by the pages given back once a column is
  read (above): nothing of a column is held from one pass to the next, and the columns are read in their order. The
  sums are the same in any order, and the proof does not change.
- **Found, and decided by the maintainer: the record's run on the laptop restarted, its other programs closed.** The
  exit test's sixth run, with the pages given back as above, swapped out 79,616 pages (1.3 GB) during the control,
  M15's slice at 1,024 positions, which this work did not change and which had not swapped in the five runs before;
  the laptop's other programs then held about 19 GB of their memory compressed and 7.3 GB of swap (`vm_stat`,
  `sysctl vm.swapusage`). The run was cut short 6.5 minutes into the full request, with no swap-out in it until then,
  when the session running it ended. On 8 Dec 2026 the maintainer decided to restart the laptop and keep its other
  programs closed for the next run, the seventh, which is the record's. The criterion stays as the plan set it: the
  machine swaps out no page during the control and the requests.
- **Decided: crates/model's forward pass in the witness computes its products with crates/model's own row
  functions, the rows in parallel** (`Rows`, in `crates/tensor/model-prove`, beside crates/model's `Direct`, which
  computes the same rows one after the other; crates/model is not changed). Why: in a trial of the full request at a
  piece of 2^26 before it, the witness took 364.6 s (measured), and that pass computes about as many products as the
  witness's own, whose products ran in parallel already. A test holds `Rows` to `Direct` for each kind of product.
  **Found: it did not shorten the witness**: 383.8 s with it in the exit test's first run, at the same piece
  (measured), and 459.5 s in the run of the record, at 2^25, which writes the mapped files back after each block.
  What holds the witness is not the forward pass's products. M19's witness does not time its parts; M20's is to time
  each (the forward pass, the cells and the products' outputs, the uses of the tables' rows, the table of
  exceptions).
- **Decided: M19's exit test takes the place of M18's in `scripts/test-all.sh`.** Why: M19's tamper cases need a cut
  domain, which M18's request at M18's piece of 2^24 does not have, so M18's script no longer runs on this code; M19's
  exit test proves M18's request again, at 2^22, where the logits are cut, and runs the 47 cases there.
  `scripts/m18-exit-test.sh` gives M18's record at its commit (6e53dfc), and the record stays as history, as those
  of M2 to M5 did after M7.
- **Found: the leaves stay padded.** At 512 + 512 tokens a lookup's leaves still cover its domain's padded side:
  5,291,232,453 leaves where section 3 counts 3,262,477,312 lookups (1.62 times, derived). Cutting made the model fit
  every piece from the largest lookup up; it does not lay the leaves by boxes. The lookup phases took 255.7 s of the
  proof's 1,639.9 s (16 %); if their time were in proportion to the leaves, which is an assumption, leaves laid box
  by box would take 98.1 s less, 6 % of the proof (derived, `model/m19_full.py`). Laying them so is left open.
- **Found: the arguments, derived again from the statement proved** (`tensor model-sizes` and `tensor model-prove`).
  At 512 + 512 tokens the statement has 180 arguments at the run's piece of 2^25, with 105 sumchecks of cut domains;
  102 at 2^26, with 52, and 27 at 2^28, the cards' piece, with 1; the plan counted 105, 53 and 14 from section 3's
  lookups in boxes. The further sumchecks give 2,963 values, where every input but a product's output would be
  16,983, and the zero-checks 12,014 (counted by the prover on its statement).
- **Found: the full request on the laptop.** It took 2,099.4 s, 35.0 minutes (measured; the witness 459.5 s, the
  proof 1,639.9 s), 105.2 times the control, M15's slice at 1,024 positions proved just before in 19.952 s, which is
  0.96 times its time in M15's record after Q35 (derived). That is 1.57 times the plan's projection at 2^25,
  1,336.7 s (projected from M15's unit times): the commitment, the lookup arguments and the opening of `R` took less
  than projected; the zero-checks 5.61 times, the batching 10.63 times, the products 24.40 times and the witness
  20.65 times. Those phases read the request's values from the mapped files, which are more than the laptop's
  memory; how much of their time is the disk's was not measured. The prover's peak footprint was 7.17 GB and its
  resident set 11.74 GB with the mapped files' pages; the files took 31.4 GB on disk (derived); the machine left
  16.80 GB free, inactive or speculative before the request, and swapped out no page (measured). The proof is
  9,638,768 bytes, verified natively in 0.270 s.
- **Found: the verifier's gas of the full request**, in one tree a lookup argument at a piece of 2^25: 337,498,032
  PGU as SP1 reports it, 3.51 x 10^8 with the input rows (derived), 1.17 of D-024's line in that form and at that
  piece, and 1.99 times the plan's projection there, 1.76 x 10^8 (projected). The stage "claim" is 17 % of it; the
  zero-checks, with the sumchecks of cut domains, 21.6 %, 4.37 times section 4's price (Q36). SP1's own part at
  M12's rate would be 41.98 s on M12's third machine (projected). As the maintainer decided on 8 Dec 2026, D-024's
  line does not stop items 14 and 15. The gas at the cards' piece of 2^28, 27 arguments, is M20's to measure.
- **Documents.** The record; `RESULTS.md` (M19's section and row); the roadmap; the note (sections 11 and 12);
  `docs/05-open-questions.md`; `BUILDING.md`, `crates/README.md`, `CLAUDE.md`, `scripts/test-all.sh` and CI.

## 8 Dec 2026: milestone M20, GPT-2 124M's full request with build B on one L40S (roadmap item 14)

GPT-2 124M's full request `tests/requests/gpt2-512x512.txt`, 512 + 512 tokens, proved with build B on one rented
L40S: the passes of the prover on the card (`crates/tensor-card`), the witness and the rest on 15 of the machine's
CPUs, at a piece of 2^28; then SP1's compressed proof of the whole request's verifier (M19's guest program, unchanged)
made on the same card and verified on the laptop with SP1 6.10.0's verifier. The H200 of item 15 ran first with the
same code (M21, the next entry). Record: `research/runs/M20-card.md`; figures: `python3 -I model/m20_card.py`
(`tests/stage4/test_m20_card.py`). The exit test passed on the card, items 1, 2, 3, 5 and 7 (items 4 and 6
are M19's): the request in 395.376 s, 438.555 s with SP1's compressed proof, 16,575 times the serving time of
M12's third machine (derived), with the control at 0.999 times that machine's. 0.972 GPU-hours on four machines,
three of which never ran (derived); M21's entry gives the two milestones' together.

- **Built.** `crates/tensor-card`, a workspace of its own without SP1: the passes of the whole request's prover that
  a card takes, as one table of functions (`include/card/api.h`) given by the host's build (`ffi/host.cpp`, C++
  through `cc`) and by the card's (`cuda/card.cu`, NVIDIA's compiler, the feature `cuda`, on a rented machine only),
  from the same source (`include/card/`, on the field of `crates/tensor-gpu/include/zk/`, which it does not change);
  `CardEngine`, the prover's passes made of the table's functions. In `crates/tensor/model-prove`: the trait `Engine`
  (`engine.rs`), whose `Cpu` is the prover's own passes, unchanged, and `prove_with`; the witness's parts (the
  embedding, each block, the head) at once when the store is in memory. In `crates/tensor-host`: `tensor
  card-prove`, `card-sp1-prove` and `card-sp1-verify` (features `card-host`, `card`, `cuda`). The kit:
  `scripts/m20-paths.sh`, `m20-bundle.sh`, `m20-gpu.sh`, `m20-local.sh`, `tests/m20/test_scripts.py`,
  `model/m20_card.py`, `tests/stage4/test_m20_card.py`. Neither recorded program changed, nor any guest program.
- **Decided: the card's passes behind a trait, the CPU's passes its first engine, unchanged.** Why: the CPU prover's
  proof is the reference; the card's check holds a proof made with the card's functions to it, word for word
  (`crates/tensor-card/tests/engine.rs`), on the host's build on the laptop and on the card's on the rented machine
  before any time is taken.
- **Decided: one source for the host's build and the card's.** Why: the laptop has no card; the host's build runs the
  same functions through the same table, so every pass but the card's memory and launches is tested on the laptop.
- **Decided: on the card's machine the store is in memory and the witness's parts run at once.** Why: the machine's
  memory holds the request's cells; on the laptop, which does not, the parts run one at a time with M19's mapped
  store.
- **Decided: nvcc builds the card's code once before M5's set-up**, apart from cargo's build. Why: the card's code had
  never been through nvcc before the rental; an error then costs minutes of the machine, not the set-up's. It went
  through for `sm_89` and `sm_90` at the first try, and nvcc printed nothing. In cargo's build the host's C++
  compiler warns that it ignores the `#pragma unroll` lines of `crates/tensor-gpu/include/zk/sha256.cuh`, which are
  for the card.
- **Decided: item 15 before item 14's card.** No L40S could be had on 8 Dec between 10:06 and 10:52 UTC: one machine
  never started and was released after 22 minutes, and two more were refused for want of free cards before they were
  scheduled. An H200 could be had at once. The order changes nothing either milestone measures: the card's check
  runs first on whichever card comes first. This L40S was rented at 11:57 UTC, once the H200's run had ended.
- **Found: the bundle lacked a file that a manifest of it declares.** On the second H200 the build stopped at once:
  `crates/tensor/prove/Cargo.toml` declares the example `counts`, and cargo refuses a manifest whose declared file is
  missing, even when it builds no example. No cargo runs in the stand-ins of `tests/m20/test_scripts.py`, so they could
  not show it. Fixed (`d806630`): `scripts/m20-paths.sh` holds `crates/tensor/prove/examples`; the test checks that
  every target a manifest of the bundle declares has its file there, and it failed on the old list; and
  `scripts/m20-bundle.sh` rehearses the machine's build from the archive alone, offline, with the host's build of the
  card's passes, and checks that it prints the bundle's line of the whole request's verifier. The rehearsal's first
  form set cargo's target folder, and SP1's build then looked for the guest program files there and not where the
  machine puts them: it builds as the machine does now.
- **Found: the version a proof of SP1 6.10.0 carries is `v6.1.0`,** SP1's circuit version, which its verifier
  compares with its own before it reads the proof (`research/evidence/sp1-findings.md`, H22). `model/m20_card.py`
  had expected the crates' 6.10.0 there; it requires `v6.1.0` now.
- **Found: the full request on the L40S.** The witness took 130.007 s and the proof 265.368 s, 395.376 s, and SP1's
  compressed proof of the guest's run 43.179 s on the card: 438.555 s in all, 16,575 times the serving time of a reply
  on M12's third machine, 0.026460 GPU-seconds (measured there with vLLM); the control, SP1's smallest compressed
  proof, took 1.604 s here and 1.606 s there, 0.999 times (derived). That is over the goal of 10,000 times and under
  B's line of 20,000: B's stop rule, which needs every card timed over the line, is not met. The tensor proof, 27
  lookup arguments at a piece of 2^28 with one sumcheck of a cut domain, 6,295,904 bytes, was accepted natively in
  0.254 s; SP1's compressed proof, 1,276,835 bytes, was VERIFIED on the machine and on the laptop. The card's peak
  memory was 32,883 MB of 47,676 MB.
- **Found: two thirds of the time on the CPUs.** 261.275 s, 66.1 % of the witness and the proof, was work on the
  machine's CPUs: the witness, whose largest part is the uses of the tables' rows (101.899 s), and the host's work
  inside the card's passes, whose largest part is laying out the inputs each lookup argument's leaves read (87.907 s).
  The rest, 134.101 s, is the card's work, what waits for it, and the CPUs' work that the passes do not time apart.
  How much of the CPUs' part a card would take was not measured.
- **Found: beside the projections.** M16's projection for an L40S, in the same form, put the tensor proof at 15.57 s,
  SP1's own part at 13.91 s and the multiple at 1,114 times serving (projected): here 25.4, 3.10 and 14.9 times those,
  on a machine whose control took 0.897 times M16's L40S's. M16's bench timed the card's passes alone, on synthetic
  input, and put the witness and what it did not time on the card at the serving run's share of the card's peak
  rates, which was an assumption; here the witness and part of each pass ran on the CPUs. Item 14's plan at 2^28
  counted 14 lookup arguments (projected): 27 here, as M19 found.
- **Found: the verifier's gas at the cards' piece**, in one tree a lookup argument at 2^28: 238,388,162 PGU as SP1
  reports it, 247,129,191 with the input rows (derived), 0.82 of D-024's line in that form and at that piece, and 2.35
  times the plan's projection there, 105,341,437 PGU. As the maintainer decided on 8 Dec 2026, D-024's line does not
  stop items 14 and 15.
- **Found by CI: M16's kit did not leave out M20's files.** `tests/m16/test_scripts.py` refused M16's bundle of M5's
  files, which kept `crates/tensor-card`, new in M20, whose manifest depends on `crates/tensor/verify`, which that
  bundle leaves out. M20's files are now in M16's list (`scripts/m16-paths.sh`), as each milestone's files have been
  since M16, and M20's list is M16's. M20's bundle had left them out already, so the cards' runs are not touched.
  `scripts/m16-local.sh` had not been run on the laptop, since no file of M16's kit had changed: a new crate changes
  what that kit's test reads.
- **Found by CI's second run: a race in a test of M5's scripts.** `test_the_samples_of_the_cpus` in
  `tests/m5/test_scripts.py` read a command's share of 55.6 % where it expects 50.0 %. Its stand-in moved the made-up
  counters on its own clock, and a step fell between the sampler's read of the machine and its read of the command:
  10 steps of the command over 9 of the machine. The counters now move inside the stand-in for nvidia-smi, which the
  sampler calls before it reads them, one step more at each sample, so no step can fall between the two reads. The
  script (`scripts/m5-gpu-run.sh`) is not changed. The test passed 12 times in 12 on the laptop, with the stand-in run
  under dash as on CI.
- **Documents.** The record; `RESULTS.md` (M20's section and row); the roadmap (item 14); the note (section 12);
  `docs/05-open-questions.md` (Q26); `BUILDING.md`, `CLAUDE.md`; `research/evidence/sp1-findings.md` (H22). The
  README's row of stage 4 is the maintainer's to change, as the maintainer decided on 8 Dec 2026; it is not changed
  here.

## 8 Dec 2026: milestone M21, GPT-2 124M's full request with build B on one H200 (roadmap item 15)

GPT-2 124M's full request `tests/requests/gpt2-512x512.txt`, 512 + 512 tokens, proved with build B on one rented H200
with M20's code (commit `d806630`): the passes of `crates/tensor-card` on the card, the witness and the rest of the
prover on 15 of the machine's CPUs, at a piece of 2^28; then SP1's compressed proof of the whole request's verifier
(M19's guest program, unchanged) made on the same card and verified on the laptop with SP1 6.10.0's verifier. It ran
before M20's L40S, as M20's entry says. Record: `research/runs/M21-card.md`; figures: `python3 -I model/m20_card.py`
(`tests/stage4/test_m20_card.py`). The exit test passed on the card, items 1, 2, 3, 5 and 7 (items 4 and 6 are
M19's): the request in 444.427 s, 485.761 s with SP1's compressed proof, 47,538 times the benchmark's serving time of a
reply on an H200 (derived; that serving time asserted, with no control here). 0.786 GPU-hours on three machines,
1.758 with M20's four, of the cap of 10 for items 14 and 15 (derived).

- **Found: the full request on the H200.** The witness took 149.642 s and the proof 294.785 s, 444.427 s, and SP1's
  compressed proof of the guest's run 41.334 s on the card: 485.761 s in all, 47,538 times the serving time of a reply
  on an H200 that the inference-proofs benchmark gives, 0.010218 GPU-seconds (asserted: release v1.0, 4 Dec 2026; no
  serving run of this project was made on an H200). That is over the goal of 10,000 times and over B's line on this
  card; B's stop rule, which needs every card timed over the line, is not met, the L40S of M20 being under it at
  16,575 times. The control, SP1's smallest compressed proof, took 1.653 s, 0.619 times M16's H200's (derived), which
  has no serving run beside it either. The card's peak memory was 32,883 MB of 150,121 MB.
- **Found: the same tensor proof on both cards.** The proof is M20's L40S's file byte for byte (SHA-256
  `ee299cfa...`); SP1's compressed proofs of the guest's run differ between the two machines, and both verify. The
  guest's gas is therefore M20's: 247,129,191 PGU with the input rows, in one tree a lookup argument at 2^28.
- **Found: two thirds of the time on the CPUs here too.** 302.792 s, 68.1 % of the witness and the proof, was work on
  the machine's CPUs: the witness, whose largest part is the uses of the tables' rows (119.476 s), and inside the
  card's passes the laying out of the lookups' inputs (97.745 s). The rest, 141.635 s, is the card's work, what waits
  for it, and the CPUs' work that the passes do not time apart. As on the L40S, most of the request's time is the
  CPUs', so the card sets only part of it.
- **Found: beside the projections.** M16's projection for an H200, in the same form, put the tensor proof at 13.33 s,
  SP1's own part at 14.79 s and the multiple at 2,752 times serving (projected): here 33.3, 2.79 and 17.3 times those,
  on a machine whose control took 0.619 times M16's H200's.
- **Found: a helper changed while it ran held a machine.** The laptop's helper that fetches the results and releases
  the machine was changed while it ran the third H200, and stopped on the change after `M20 GPU DONE`, before
  releasing it. The results were fetched by hand, their SHA-256 compared with the machine's, and the machine released
  12 minutes after its run ended; those minutes count in the GPU-hours. M20's L40S ran from a copy of the helper that
  nothing changed.
- **Documents.** The record; `RESULTS.md` (M21's section and row); the roadmap (item 15 done); the note (section 12);
  `docs/05-open-questions.md` (Q26); `BUILDING.md`, `CLAUDE.md`. The README's row of stage 4 is the maintainer's to
  change; it is not changed here.

## 8 Dec 2026, evening: roadmap items 16 to 19 set (build B's proof faster on the card)

The maintainer set four items after M20 and M21, for one session, end to end (`plan/DECISIONS.md`, D-025, the note of
this evening; `plan/ROADMAP.md`, items 16 to 19): where the card's time goes (milestone M22), the work on the CPUs
moved onto the card (M23), a smaller step for SP1 (M24), and serving measured on an H200 (M25). GPT-2 124M only; a cap
of 4 GPU-hours for the four together, a ceiling and not a budget.

- **Decided here: the README is not changed.** Its row of stage 4 is the maintainer's to change, as the maintainer
  decided on 8 Dec 2026, and its "Next" column already says that GPT-2 124M's full request on the cards comes before
  Gemma 3 270M's and larger models; items 16 to 19 are inside that step.
- **Decided here: the stop rules of the four items.** B's (D-025) for each. Item 16: a timer that changes the proof's
  bytes is taken out. Item 17: a part moved to the card whose proof is not the CPU prover's after one fix stays on
  the CPUs. Item 18: a change that would need a recorded program to change stops the item. Item 19: if the serving
  run cannot be made as `research/runs/serving-time.md` made it, the H200's multiple stays over the asserted time.

## 8 Dec 2026, night: milestone M22, where the card's time goes (roadmap item 16)

Each function of the card's table was timed in a proof of GPT-2 124M's full request on one rented L40S, in M20's way
and with the lookups' inputs read on the card, with the proof's bytes unchanged
(`research/runs/M22-card.md`; `python3 -I model/m22_card.py`).

- **Found: in M20's way the card worked for 4.2 % of the request.** Of 397.317 s, the card's work was 16.520 s, the
  moving of data 7.143 s, and the host's work 373.587 s (measured; the split derived). The zero-checks' 116.275 s
  were the CPUs laying each domain's inputs out from the committed cells (99.952 s) and the boxes' values (7.211 s);
  the trees' leaves (92.506 s) and the uses of the tables' rows (101.224 s) were two more passes of the CPUs over the
  same inputs.
- **Fixed in the same code: the inputs are read on the card.** The card keeps the witness's cells and reads each
  domain's inputs from them, counts the tables' rows, makes the commitment's columns and computes the boxes' values
  there. The profiled run in that way took 79.454 s on the same machine. All four proofs of the request on the
  machine are one file, byte for byte, with the SHA-256 of M20's proof; no timer changed a byte.
- **Decided here: one machine's run for items 16, 17 and 18.** The timing runs need the exit test before them, since
  each proof is compared with its proof; item 17's exit test is that exit test, and item 18's step of SP1 is its last
  step. Three rentals would have repeated SP1's set-up, the build and the card's check. The run in M20's way is kept
  on the same machine because two machines' CPUs differ. So the L40S ran the build of items 17 and 18 (commit
  `9eac70c`), and M22's record holds the whole run; M23's and M24's records read their parts of it.
- **Found: the first machine stopped at the card's check.** A round of a zero-check did not hold on the synthetic
  models with the card's table; the script stopped before any time was taken, and the machine was released. The
  card's build of the table keeps small buffers and the encoders' tables in the build, for one caller; the check ran
  its two tests in two threads on the one card, and M22's longer check made them meet. The laptop did not reproduce
  it with the host's table, at four numbers of threads or with its buffers filled with a pattern.
- **Decided here: one caller at a time, and the tests take turns.** Every function of the card's table takes one
  lock, and on a card the two tests take turns. The second machine's check passed. No run isolated the two threads
  as the cause on a card: that would have cost a third machine, and the lock closes what the code shows whether or
  not it was the cause. The prover calls the table from one thread, so M20's and M21's runs were not exposed.
- **Found on CI's Linux: the syntax check of the card's code failed with the lock's header.** `cuda/card.cu`
  includes `<mutex>` since the lock; with clang 18 and GCC 14's library on ubuntu-24.04 that reaches `<limits>`,
  which declares `numeric_limits<__float128>` when the compiler says the host has that type, and on the card's side
  clang defines the host's macros while the card's target refuses the type. The stub that stands in for NVIDIA's
  header in the check (`crates/tensor-card/cuda/stub/cuda_runtime.h`) now takes the host's two macros back on the
  card's side, before any header of the library; GCC 14's `bits/c++config` and clang 18's `InitPreprocessor.cpp`
  and `X86.cpp` were read for it. On the laptop the check passed before and passes after. Nothing of `card.cu`
  changed: the stub is not in the rental's bundle, and on a card the file is built by nvcc with NVIDIA's headers,
  as in this record's run.
- **GPU-hours:** 0.875 on two machines (derived), of the cap of 4.
- **Documents.** The record; `RESULTS.md` (M22's section and row); the roadmap (item 16 done); the note (section 13,
  new: the plan of items 16 to 19, and what M22 found); `docs/05-open-questions.md` (Q26); `BUILDING.md`,
  `CLAUDE.md`. The README's row of stage 4 is the maintainer's to change; it is not changed here.

## 8 Dec 2026, night: milestone M23, the CPUs' work moved onto the card (roadmap item 17)

M20's exit test passed again on one rented L40S with the lookups' inputs read on the card
(`research/runs/M23-card.md`, whose run is the one of `M22-card.md`; `python3 -I model/m23_card.py`).

- **Measured: 107.025 s, 4,045 times serving, within the goal.** The witness 30.836 s, the proof 46.820 s, SP1's
  compressed proof 29.369 s; over the serving time of M12's third machine (another machine with an L40S), with the
  control at 1.024. M20's run was 438.555 s and 16,575 times, its control 0.999. On the same machine M20's way took
  394.475 s for the witness and the proof, where the card's way took 77.656 s. The proof is M20's file, byte for
  byte; no domain was counted again on the CPUs.
- **What moved.** The card keeps the witness's cells from the moment they are made; a domain's inputs are read from
  them on the card for the lookup arguments' leaves and for the zero-checks; the uses of the tables' rows are
  counted there; the commitment's columns are made there from the cells; the boxes' values are computed there.
- **Decided here: the trees and the rest of the witness are not moved in this session.** Item 17 names them after
  the inputs and the rows' uses, and its target, under 10,000 times on the L40S, is met without them. The trees are
  Poseidon2 hashes: on a card they need the permutation written for the card and held to SP1's, word for word, and
  this repository writes none of its constants down (`CLAUDE.md`), so they would have to be read from SP1's crates
  at run time and sent to the card. The witness's cells follow the integer model's forward pass and its saturations,
  which would have to be written a third time, for the card, and held to `crates/model`. Each is more than a step of
  the kind this milestone made, and neither was started. They are 55.647 s of the request's 77.656 s, with the
  forward pass and the products' sumchecks (derived). They are open; what comes next is the maintainer's to set.
- **Not a stop rule:** no part moved to the card gave another proof than the CPU prover's.
- **Documents.** The record; `RESULTS.md` (M23's section and row); the roadmap (item 17 done); the note (section
  13); `docs/05-open-questions.md` (Q26); `BUILDING.md`, `CLAUDE.md`. The README's row of stage 4 is the
  maintainer's to change; it is not changed here.

## 8 Dec 2026, night: milestone M24, a lighter verifier of the whole request in SP1's guest (roadmap item 18)

The whole request's verifier does less work in SP1's guest, with the proof's bytes and what is checked unchanged
(`research/runs/M24-guest.md`; `python3 -I model/m24_guest.py`).

- **Measured: 150,963,988 PGU reported on the card's proof, where M19's guest gave 238,388,162.** With the input
  rows 159,705,017 PGU against 247,129,191 (derived), in the form of one tree a lookup argument at a piece of 2^28.
  SP1's compressed proof of the guest's run took 29.369 s on the L40S of M22's record; M20's took 43.179 s on
  another machine with an L40S (the controls 1.645 s and 1.604 s).
- **Found first: where the guest's cycles went.** SP1's profiler, in a temporary build, showed about three tenths of
  the sampled cycles in the guest's default allocator (`research/evidence/sp1-findings.md`, H23). The rest of the
  search read the verifier's own code for work done twice.
- **Decided here: a lighter verifier, not fewer lookup arguments.** Item 18 named both. Fewer arguments would
  change the statement, the prover on the card and the proof's bytes, for a stage that is 19,852,327 PGU of the
  reported gas; the four changes kept took 87,424,174 PGU off it with the proof unchanged (derived), so the card's
  runs of items 16 and 17 could go on with one proof. The form and the count of the lookup arguments stay as M20
  measured them: 27 arguments and one sumcheck of a cut domain at a piece of 2^28.
- **Decided here: the bump allocator, in this guest only.** It never frees, so the guest's memory grows with the
  statement; the full request's runs ended at both pieces. The slice's and the block's guests keep SP1's default
  allocator, so their programs are those of M15's and M17's records.
- **Decided here: the batching is copied, not changed in place.** `crates/tensor/verify` is the slice's and the
  block's verifier too: a changed line there would change their two guest programs and need M15's and M17's exit
  tests again. The whole request's verifier has its own copy with the kept points; a change to one is made in both
  (`CLAUDE.md`).
- **Tried and kept as trials:** the list of kept points at 4, 16 and 64 in place of 8 gives 156,012,586,
  151,925,924 and 156,710,380 PGU; 8 is the least of the four. Each change taken out alone: 190,778,784 without the
  bump allocator, 170,022,514 without the kept points, 159,508,291 without the tables of the public inputs,
  161,386,225 without the copied boxes.
- **The exit test** (`scripts/m19-exit-test.sh`, 3,242 s, exit code 0) passed with the new guest program (857,296
  bytes, SHA-256 `aecc1086…1371`). Its 47 tamper cases were each refused natively and in the guest for its reason,
  which shows that these changes were refused, and nothing about changes that were not tried. Neither recorded
  program changed; the tests that hold them to their `program.txt` pass.
- **Not a stop rule:** no change under `crates/guest`, `crates/guest-gemma3`, `crates/model`, `crates/gemma3`,
  `crates/claim` or `crates/check` was needed.
- **Documents.** The record; `RESULTS.md` (M24's section and row); the roadmap (item 18 done); the note (section
  13); `docs/05-open-questions.md` (Q25); `research/evidence/sp1-findings.md` (H23); `crates/README.md`;
  `BUILDING.md`, `CLAUDE.md`. The README's row of stage 4 is the maintainer's to change; it is not changed here.

## 8 Dec 2026, night: milestone M25, serving measured on one H200 and the full request proved on the same machine (roadmap item 19)

GPT-2 124M's full request was proved with the build of M22 to M24 on one rented H200, and GPT-2 124M was then served
on the same card (`research/runs/M25-card.md`; `python3 -I model/m25_h200.py`).

- **Measured: 111.614 s with SP1's part, and 0.013407 GPU-seconds a served reply: 8,325 times serving.** The
  witness 34.833 s, the proof 48.987 s, SP1's compressed proof 27.793 s, VERIFIED on the machine and on the laptop.
  Both halves of the multiple are of one machine. M21's run, on another machine with an H200, took 485.761 s; SP1's
  smallest proof took 0.942 times M21's machine's here.
- **Beside it: 10,923 times over the benchmark's serving time**, 0.010218 GPU-seconds, which is asserted and was
  not reproduced. This machine served a reply in 1.312 times that. The serving set-up is the one of
  `research/runs/serving-time.md`, untuned, and it did not fill the card: 32.9 % utilisation on average while a
  model was loaded. Both multiples are given wherever the H200's is quoted (`CLAUDE.md`).
- **The tensor proof is M20's and M21's file, byte for byte**, and the L40S's of M22's record.
- **Decided here: the H200 after the L40S, with the same bundle.** The bundle went to the H200 only once the L40S
  had passed its card's check, so that a second failure of the check could not cost an H200's time too; the H200
  then ran while the L40S made its timing runs. No timing runs on the H200: the split is the L40S's, and the hours
  were kept for serving.
- **Decided here: serving by the unchanged script, after the proofs.** `scripts/serve-gpt2-gpu.sh` ran as on M12's
  third machine, with SP1's GPU server stopped and the card's memory free, not bound to 15 CPUs, as that record ran
  it. Its two files' SHA-256 were compared on the machine.
- **B's stop rule (D-025) is not met** with this build: 8,325 times on the H200 and 4,045 times on the L40S.
- **GPU-hours of items 16 to 19:** 0.276 for the L40S that stopped at the card's check, 0.599 for the L40S of M22
  and M23, 0.634 for this H200: 1.509 of the cap of 4 (derived from the MACHINE lines; not a billed figure). After
  each release the count of what was left rented read zero.
- **Open, and the maintainer's to set:** the Merkle trees and the witness's cells on the card; a serving set-up
  that fills an H200; Gemma 3 270M's full request with build B; larger models.
- **Documents.** The record; `RESULTS.md` (M25's section and row); the roadmap (item 19 done, nothing in Now); the
  note (section 13, with a table of before and after); `plan/DECISIONS.md` (a note under D-025, which decides
  nothing); `docs/05-open-questions.md` (Q26); `BUILDING.md`, `CLAUDE.md`. The README's row of stage 4 is the
  maintainer's to change; it is not changed here.

## 9 Dec 2026: roadmap item 20 set and built (the trees and the witness's products faster on the CPUs)

After M25 the maintainer asked whether the projection of 8 Dec is still in reach, and agreed to go on with the three
parts that M23 left to the CPUs (the Merkle trees, the witness's cells with the forward pass, the products'
sumchecks), GPT-2 124M only, with a ceiling of 3 GPU-hours for them. This entry is the work before the card's run;
the run's entry follows.

- **Found: SP1's permutation takes several states in one call.** Its field has a packed form where the build's CPU
  has vector instructions, and `Poseidon2` is a permutation of packed states with the same constants
  (`research/evidence/sp1-findings.md`, H24). `tensor_host::native_many` uses it, and the trees are made with it
  (`tensor_prove::merkle::Many`, `Tree::new_many`, `pair_tree_many`, `leaves_of_states_many`;
  `tree_of_states_many`; `CardEngine::trees_with`). On the laptop, where the width is 4, a permutation took 307.2 ns
  in a call of many and 582.9 ns alone (measured once: `cargo test --release --test many -- --ignored --nocapture`
  in `crates/tensor-host`, 2^20 states, one thread).
- **Decided here: the trees stay on the CPUs, with SP1's own permutation.** The other way is the permutation written
  for the card, its constants read from SP1 at run time. That is new code for the card that only a rented card can
  check, and it would stand beside SP1's as a second implementation. The packed form is SP1's code and SP1's
  constants, and the laptop holds it to the plain form. If the trees' time is still large after the card's run, the
  card's permutation is what is left to try.
- **Decided here: the rented machine's build is for its own CPU** (`-C target-cpu=native` in `scripts/m20-gpu.sh`,
  recorded on the BUILD line). Without it an x86-64 build has no packed form. The machine builds no guest, so the
  flag reaches no guest program. The control, SP1's smallest proof, is built by M5's scripts without the flag, as
  before.
- **Found: the witness computed its matrix products in 64-bit loops that the compiler does not turn into vector
  instructions**, and its mix read each position's values far apart. A sampled profile of the witness on a request
  of 256 + 256 tokens on the laptop had about four tenths of the samples in them (read once; not a figure of a
  record). They now go through crates/model's own `linear_rows` and `dot` where 32 bits hold the sums (a row whose
  entries' sizes sum below 2^24; a head whose largest query, key and width multiply below 2^31), and in 64 bits
  otherwise; the mix goes position after position. The integers are the same: the witness still compares its
  residual stream and logits with crates/model's, and the tests hold the proof to the CPU prover's.
- **Found: a place of a cell was found through a second read of memory** (a box's runs in a vector of their own).
  The runs are now beside the box (`Locator`, at most four; GPT-2's boxes have at most three).
- **Decided here: the witness's cells are not moved to the card in this item.** They are the integer model written a
  third time, for the card, and held to the two others; the products and the place of a cell were cheaper to mend
  first. What the cells still cost is in the card's record, part by part (`RESULT card_witness_part`).
- **Not done: the products' sumchecks on the card** (4.6 s in M23's exit test). They read the committed columns at
  places the card's table has no function for yet.
- **Checked on the laptop:** `crates/tensor` (the new `tests/trees.rs` holds the trees made many states to a call to
  the others, digest for digest, with the stand-in), `crates/tensor-card` (both ways of making a tree against the CPU
  prover's proof, word for word), `crates/tensor-host`'s `tests/many.rs`, and `tensor card-prove` on GPT-2's request
  of 16 + 16 tokens with the host's table: the proof with the trees many states to a call, the proof with them a
  state at a time (`single`), and M22's proof of that request are the same bytes.
- **No guest program changed.** The changes are under `crates/tensor/prove`, `crates/tensor/model-prove`,
  `crates/tensor-card` and `crates/tensor-host`; the guests reach none of the first three, and the host crate is not
  a guest. Neither recorded program changed.

## 9 Dec 2026: the second part of item 20 built (the witness's cells copied a run at a time)

M26's run on the L40S (the entry of its record follows) timed each part of the witness's cells for the first time:
the longest took 6.257 s and the cells as a whole 20.174 s. The 13.9 s outside the parts, and the parts themselves,
are what this entry's build changes, before a second run on each card (milestone M27).

- **Found: the cells' memory was written twice, the first time on one thread.** `vec![Gl::ZERO; n]` writes every
  element, since the compiler knows no zero form of `Gl`; the witness made its segments so, 3,524,378,227 cells of
  8 bytes for the full request (`tensor model-sizes`, `request_used` at 1,024 positions), before any part started. `zeros` (`crates/tensor/model-prove/src/store.rs`) takes the memory from the system as zeros: a page is
  given when a part first writes it.
- **Found: writing the cells, not computing them, is most of a part's time.** On the laptop, on a request of 256 +
  256 tokens, block 0's scores took 0.475 s and its GELU with Quantise 0.620 s; with the writes left out, 0.062 s
  and 0.055 s; with each cell's place found but nothing stored, 0.133 s and 0.123 s (temporary timers, each read
  once beside thirteen other parts; not figures of a record). A row's cells go to about twenty columns in turn, each
  column its own segment of memory, so each store lands far from the one before it.
- **Decided here: the writer keeps a column's values and copies them a run at a time** (`Wr`: `held`, `copy`,
  `end`; `Locator::span`). The 40 places that write cells are unchanged. The other way, each loop rewritten to fill
  a column at a time, is more code for a gain that the copy already has most of. A column's values reach it in the
  order they were given; a value outside the column's boxes must still be zero.
- **Checked on the laptop:** the tests of `crates/tensor` and of `crates/tensor-card`; `tensor card-prove` on
  GPT-2's request of 16 + 16 tokens with the host's table, whose proof is M22's of that request byte for byte.
- **Not done: the products' sumchecks.** Timed on the laptop at 256 + 256 tokens, the binds of the 102 products
  took 0.98 s together and their boxes' values 0.71 s, spread over many products (a temporary harness, read once):
  no one change would take much of the phase. **Not done: SP1's packed permutation taken apart** from the moving of
  states into and out of its form; on the laptop, at a width of 4, the permutation alone took what the whole call
  took, and the rented machines' width of 16 was not timed apart.
- **No guest program changed**, and neither recorded program: the changes are under `crates/tensor/model-prove` and
  `crates/tensor/prove`.

## 9 Dec 2026: milestone M26, the trees and the witness's products faster on the CPUs, on one L40S and one H200 (roadmap item 20)

The first part of item 20 run on two rented machines, from 23:36 on 8 Dec to 00:33 on 9 Dec (UTC), with the bundle
of commit `b1eeef2` (`research/runs/M26-card.md`, `research/runs/M26-h200.md`; `python3 -I model/m26_card.py`, and
the same with the H200's record). 0.329 GPU-hours for the L40S and 0.664 for the H200: 0.993 of the ceiling of 3
(derived from the records' `MACHINE` lines).

- **Measured on one L40S:** the request in 53.014 s (the witness 24.531 s, the proof 28.483 s) and SP1's compressed
  proof of the guest's run in 28.420 s, VERIFIED there and on the laptop: 81.434 s, 3,078 times the serving time of
  M12's third machine (derived). M23's run, on another machine with an L40S, took 107.025 s, 4,045 times; the
  control, SP1's smallest compressed proof, took 0.969 times M23's machine's here.
- **Measured on one H200:** the request in 54.515 s and SP1's proof in 25.934 s: 80.449 s, where M25's run took
  111.614 s on another machine with an H200 (the control 1.014). GPT-2 124M served on the same machine after the
  proofs took 0.013483 GPU-seconds a reply of 512 tokens (derived from three timed runs): 5,967 times serving, both
  halves measured on one machine; over the benchmark's serving time, asserted, 7,873 times. The serving set-up is
  untuned and did not fill the card (33.4 % utilisation on average while a model was loaded).
- **The trees on one machine, the same proof byte for byte:** 15.431 s a state at a time and 5.120 s at 16 states a
  call on the L40S's machine (0.332); 17.184 s and 6.507 s on the H200's (0.379). Both machines' CPUs have the
  vector instructions for a width of 16.
- **The proof is M20's file on both cards**, byte for byte (SHA-256 `ee299cfa…6859`), and the guest program is
  M24's.
- **Found: two thirds of the cells' time is outside their parts.** The cells took 20.174 s on the L40S's machine;
  their longest part took 6.257 s, and the parts run beside one another. On the H200's machine 19.762 s and
  6.225 s. The entry before this one says what that time was and what was built for it.
- **The forward pass took 1.585 s on the L40S's machine, where M23's took 4.846 s**: `crates/model`'s code,
  unchanged, in a build for the machine's own CPU. What the flag gave and what the witness's own changes gave were
  not timed apart.
- **What did not go as planned.** The first command to rent the H200 was refused by the helper outside this
  repository, before anything was rented: the L40S was still rented, and the command had not said so. The second
  said so. No time of a machine was lost.
- **B's stop rule (D-025) is not met** on either card. One proof of each kind on each machine, one serving run; no
  security claim.

## 9 Dec 2026: milestone M27, the witness's cells copied a run at a time, on one L40S and one H200 (roadmap item 20)

The second part of item 20 run on two rented machines, from 00:38 to 01:36 on 9 Dec (UTC), with the bundle of
commit `17e67c7` (`research/runs/M27-card.md`, `research/runs/M27-h200.md`; `python3 -I model/m27_card.py`, and the
same with the H200's record). 0.307 GPU-hours for the L40S and 0.648 for the H200; item 20 used 1.948 of its
ceiling of 3 (derived from the four records' `MACHINE` lines). Nothing is rented.

- **Measured on one L40S:** the request in 37.421 s (the witness 8.816 s, the proof 28.605 s) and SP1's compressed
  proof of the guest's run in 30.107 s, VERIFIED there and on the laptop: 67.528 s, 2,552 times the serving time of
  M12's third machine (derived). M26's run, on another machine with an L40S, took 81.434 s, 3,078 times (the
  control 0.983); M23's, where the item started, 107.025 s, 4,045 times (the control 0.953).
- **Measured on one H200:** the request in 40.422 s and SP1's proof in 26.011 s: 66.433 s, where M26's run took
  80.449 s (the control 1.020) and M25's 111.614 s (the control 1.034), each on another machine with an H200. GPT-2
  124M served on the same machine after the proof took 0.013791 GPU-seconds a reply of 512 tokens (derived from
  three timed runs): 4,817 times serving, both halves measured on one machine; over the benchmark's serving time,
  asserted, 6,501 times. The serving set-up is untuned and did not fill the card (33.1 % utilisation on average
  while a model was loaded), and this machine served more slowly than M25's (0.013407) and M26's (0.013483).
- **The cells:** 4.403 s on the L40S's machine where M26's took 20.174 s, and 5.153 s on the H200's where M26's
  took 19.762 s. The time outside the parts is 0.344 s and 0.357 s, where it was 13.917 s and 13.537 s; the parts
  together took 0.684 and 0.782 of what M26's took (derived). Every other part of the request took what it took in
  M26's runs, within four hundredths.
- **The proof is M20's file on both cards**, byte for byte (SHA-256 `ee299cfa…6859`), and the guest program is
  M24's.
- **SP1's step is now the largest single part**: 44.6 % of the L40S's exit test and 39.2 % of the H200's (derived).
  It took 30.107 s on this L40S's machine and 28.420 s on M26's, with the same guest program and the same proof's
  bytes: two runs on two machines, not looked into.
- **Beside the arithmetic of 8 Dec's plan** (projected, `model/m22_card.py`: 2,220 times on the L40S, 5,350 on the
  H200 over the asserted serving time): measured, 2,552 and 6,501. The projection is a direction and the measured
  request is not a test of it.
- **Decided here: both parts in one pull request**, since the second is a change to the first's witness and its
  records read the first's. **Decided here: no third part.** What is left on the CPUs is four parts of 1.6 s to
  5.2 s on the L40S's machine, and SP1's step, which the item did not name.
- **Open:** SP1's step; the Merkle trees with the permutation on the card; the cells computed on the card; the
  products' sumchecks on the card; larger pages of memory for the cells; fewer lookup arguments, which would change
  the statement and the proof; a serving set-up that fills the card; Gemma 3 270M's full request with build B.
- **B's stop rule (D-025) is not met** on either card. One proof on each machine, one serving run; no security
  claim.

## 9 Dec 2026: an outside-eyes review of build B's verifier of a whole request

Made read-only at commit `2ae4d37` by a separate agent given the code and sections 1 to 5 of
`docs/07-stage4-build-b.md`, each finding then checked against the code (`research/review-2026-12-09-verifier.md`).
Nothing was changed.

- **F1, medium, confirmed:** the guest takes the model's nine sizes as an input and commits them after the claim and
  `C`; the proof does not bind them to `R`, whose header the circuit reads at one word only (`ln_eps`). 19 changes of
  one size keep the shape of `R`'s tree. Every verifier of this repository compares the sizes and would refuse such a
  proof; `SPEC-0001` section 10 says instead that the identifier is fixed by the program. A wrong reply accepted end
  to end is plausible, not shown. Three ways to settle it, one of which changes no guest program: the maintainer's
  decision.
- **F2 to F8, information:** the statement's self-check, a comment on `reads`, a partial run's exit code 0 with
  empty public values, the weights file's validity assumed, details of the transcript, a panic at a tree of height
  0, and the host's verify line that prints `VERIFIED` before it compares the public values.
- Nothing else found in the transcript, the proof reader, the reductions, the openings or the guest, which shows
  only that nothing was found there. No security claim.

## 9 Dec 2026: roadmap item 4, the benchmark's fidelity check, on the laptop

Item 4 set and done the same day, at no cost (`research/runs/fidelity-gate.md`; `python3 -I model/fidelity_gate.py`;
the definition as read, `research/evidence/benchmark-fidelity-gate.md`).

- **Read:** RFC-0018 of the inference-proofs benchmark at its commit `bf33f043` (4 Dec 2026), its section
  "Fidelity" and its petal "Fidelity" in full, with the level file and the GPT-2 rung's fidelity run at the same
  commit. The definition is public, and so are the reference's and the controls' replies: item 4's stop rule is not
  met.
- **Measured on the laptop:** the integer GPT-2 124M's greedy replies of 512 tokens to the benchmark's 15 prompts,
  in 51.97 s (`scripts/fidelity-gate.py`). They are the claimed outputs that the benchmark's three sessions proved on
  its H200 on 4 Dec 2026, token for token, 15 of 15.
- **Derived:** the mean matched prefix 238.7 of 512, above the bar, the copy with every fourth block dropped (34.4),
  with p = 1/4096: FIDELITY held. The benchmark's petal is "Mostly met": shown above `T_upper` (37.1, p = 1/2048),
  not above `T_green` (275.0, p = 0.71). Every figure that the benchmark published for the row is the one derived
  here (`--check`). The arithmetic is this repository's, from the RFC's text.
- **Gemma 3 270M not measured:** the benchmark has no rung for it, so no prompts, reference replies, controls or bar.
- **Found on the way:** the bar is the damaged control with the lowest mean, because the 4-bit copy does not score
  above the other three damaged copies at alpha 0.05 (p = 0.30, 0.14 and 0.21).

## 9 Dec 2026: build B's guest program recorded, its own verifier, and a draft release

Part 4 of the plan to publish build B. The review's finding F1 is settled the way the maintainer decided on 9 Dec
2026: no guest changes, and the reader of a proof compares the nine sizes (`SPEC-0001`, section 10). No guest code
changed, so M27's proof stays valid. 0 GPU-hours.

- **Recorded:** build B's guest of a whole request, the program that milestones M24 to M27 ran (857,296 bytes,
  SHA-256 `aecc1086…1371`, verifying key hash `0x000e8c89…d8a6`), as `programs/tensor-model-guest` and
  `crates/tensor-model-verifier/program.txt`. The key's eight words were unpacked from the recorded `bytes32`. SP1's
  verifier accepted M27's proof against them, and SP1's set-up computed the same key from the file
  (`crates/tensor-host/tests/program.rs`, run with the three program files of M27's bundle placed and
  `SP1_SKIP_PROGRAM_BUILD=true`). The file holds no path of the laptop (its strings read).
- **Built:** `crates/tensor-model-verifier`, the command `tensor-model-verify --proof FILE --request FILE --root HEX`:
  SP1's `sp1-verifier`, no SDK, no protoc. It builds the claim of section 10 from the request file and `R`, and
  requires the public values to be that claim, then 32 bytes (`C`, reported), then GPT-2 124M's nine sizes; other
  sizes are `REFUSED sizes`. Its `read`, `open` and `program.rs` are copies of `crates/verifier`'s.
- **Measured on the laptop (Apple M4 Pro):** the verifier on M27's SP1 proof
  (`out/m27/run-h200/files/results/full.sp1`, SHA-256 `09a36778…a394`), with `tests/requests/gpt2-512x512.txt` and
  `R` = `96361072…7777`, said VERIFIED in 0.36 s and 0.48 s in its first runs after a build, and 0.03 s in two
  runs after (wall time, `/usr/bin/time -p`). The claim it built is M27's claim file byte for byte (4,162 bytes,
  SHA-256 `7e53218f…dec4`), and the `C` it reported is M27's (`733e0561…ad2f`).
  `scripts/verify-release-b.sh`, with that file under the release's name, ended with VERIFIED and 8 changed cases
  refused, each for its reason: another `R`, another identifier, a prompt token, a reply token, `n_layer` 11 in the
  file's public values, one bit of the middle byte, the file cut in half and by one byte. The crate's tests pass,
  and the test of M27's proof with `-- --ignored`. A refusal shows that this change was refused, nothing about
  changes that were not tried. No security claim.
- **Drafted, not released:** `release/v0.2.0/` (the notes and the SHA-256 of the one asset), and in
  `release/README.md` how the maintainer would make the release. No tag, no release.
- **`SPEC-0001`, section 10:** what the guest commits; the reader's three comparisons (the claim, `C`, the sizes);
  the string of `id` for GPT-2 124M's sizes, which `tests/claim.rs` holds to `Sizes::id`; and the command that
  computes `R`, `tensor model-root`.

## 9 Dec 2026: build B in the public documents

Part 5 of the plan to publish build B: the documents written as they will read on the public repository. Nothing
was run but the scripts under `model/` and their tests; 0 GPU-hours.

- **`README.md`:** build B's proof of GPT-2 124M's full request on one H200 leads the first table: 66.4 s, 6,501
  times the benchmark's serving time for an H200, which is asserted, with 4,817 times the serving time measured on
  the same machine beside it, the serving set-up untuned (derived). The first design's two rows stay as history.
  Under the table, a list of what the numbers do not show. The table of the stages gives stage 4 as built for GPT-2
  124M, from its first proof on an H200 to the newest, 47,538 to 6,501 times the benchmark's serving time
  (derived), and its column "Next" follows the roadmap. The section on checking a proof names build B's
  (`scripts/verify-release-b.sh`, the release `v0.2.0`).
- **The figures:** `model/public.py` derives build B's figures from the records of the H200's runs of milestones M21
  and M27, through the modules of `model/m27_card.py`, and holds them in `README.md` and `INTEGRATION.md`;
  `model/figures.py` draws stage 4 from them in `docs/figures/stages.svg`. Both `--check`s pass, and so does
  `model/stage4_b.py --check`.
- **`INTEGRATION.md`:** a section on build B: what its proof says and what differs (`R`, `C`, the nine sizes that the
  reader compares), the commands once per model, per request on a card and to verify, and what it cost on the H200.
  **`BUILDING.md`:** how to prove a request with build B and check its proof. **`RESULTS.md`:** a status of 9 Dec
  2026 above that of 28 Nov, and the milestones M0 to M27. **`docs/README.md`:** build B's note is of a build made.
- **`plan/ROADMAP.md`:** item 21, build B made ready to publish, in Now; Next as before, item 5's goal naming build
  B's tensor proof too; in Later, the options after item 20, not scheduled.
- **`docs/FAQ.md`:** the five questions a reader asked on 8 Dec 2026 (the matched prefix against agreement; the
  challenges' field and what the transcript takes; whether the arg-max is proved; attention without a KV cache;
  what the verifier's gas grows with), each answered from the code and the records, with no security level. The
  answer "Why GPT-2 124M first?" now says that the benchmark ran three sessions of the first design on its GPT-2
  rung on 4 Dec 2026 (`research/runs/fidelity-gate.md`).

## 11 Dec 2026: which models build B could serve (stage 1, part A)

Stage 1 of the roadmap of 10 Dec 2026 starts with a study: which operations would let build B's prover serve the most
of the most-used open-weight text models. Nothing was run but fetches of public lists and configs; no weights; 0
GPU-hours.

- **Fetched:** the Hugging Face Hub's 300 most-downloaded text-generation repositories (30-day downloads, 10 Dec 2026
  18:44 UTC) and each one's `config.json` at its commit (`research/evidence/scripts/coverage_fetch.py`); Meta's
  configs are gated and the laptop's token gets HTTP 403 on them, so Llama's are read from ungated copies. What
  configs do not say, from Transformers at commit `8a5c7dd`.
- **Found** (derived, `python3 -I model/coverage.py`, from the record `research/evidence/model-coverage-2026-12-11.md`):
  of the first 200 after 5 test fixtures, 97 are dense (48.5 %), 18 mixtures of experts (9.0 %), 85 out of reach
  (42.5 %: linear attention 61, sparse attention chosen by an indexer 10, state-space 7, short convolution 6,
  encoder-decoder 1). The 13 operations that GPT-2 124M, Gemma 3 270M, Llama 3.2 1B and Llama 3.1 8B need, 8 of them
  built for GPT-2, cover 82 of the 97 dense repositories (84.5 %, 57.3 % of all the downloads); no other operation
  brings in 3 more. Experts and latent attention would add 11 repositories (5.5 %). `docs/08-model-coverage.md`
  writes it up; `--check` holds its figures and table.


## 11 Dec 2026: one prover for many models (milestone M28; stage 1, part B)

Part B of the first stage of the maintainer's plan for build B, roadmap item 22, on the laptop, 0 GPU-hours
(`docs/07-stage4-build-b.md`, section 15).

- **Built:** the whole request's statement and its prover as a library of operations, one module an operation:
  GPT-2 124M's eight of library v1 in seven modules, its statement the one before digest for digest (`gpt2.rs`'s
  test). A model's description, format 1, 26 fields, written from `config.json` by `convert/intgpt2/describe.py` and
  read by `crates/tensor/model/src/desc.rs`, for GPT-2 124M, Gemma 3 270M, Llama 3.2 1B and Llama 3.1 8B
  (`descriptions/`); its SHA-256 goes into the transcript after the tokens and before `R` (the proof's version 6) and
  is the guest's third public value in place of the nine sizes (`SPEC-0001`, section 10, changed). One guest program
  for every model: 937,064 bytes, SHA-256 `88571c9b…`, key `0x007f2536…`, with three tamper cases of the description
  (50 in all). `R` made by streaming from the mapped weights file and saved beside it, read back by each request.
- **The stop rule, measured** (`scripts/m28-compare.sh`, `research/runs/M28-compare.md`; `model/m28_general.py`):
  the build of `a7ec9be` and this one took turns on the same requests. 16 + 16 tokens: 46.709 s and 46.505 s, the
  medians of three runs; the full request: 2,065.066 s and 2,056.266 s; the guest's gas with the input rows
  123,950,269 and 124,173,749 PGU, and 251,418,499 and 251,668,505 PGU on the full request's proof (one tree a lookup
  argument, a piece of 2^25). Ratios 0.996, 0.996, 1.002 and 1.001 (derived): met. The control moved 1.025 times
  between the two full requests. The same `R` and the same `C` in both builds.
- **A first comparison was stopped:** other programs were open, and the machine swapped during the build before's
  full request. It was run again from the start with them closed, the swap-outs read around every timed run, and
  none moved during a request.
- **`R`:** GPT-2 124M's by streaming in 15.79 s with a peak of 3.50 GiB resident, where in memory it took 15.46 s and
  4.82 GiB; saved in 0.29 s, 1,073,742,136 bytes; a request reads it back in 0.37 to 0.45 s where it made it again in
  15.4 to 15.6 s. At larger sizes, on made-up files of GPT-2's decoder (`scripts/m28-root-scale.sh`): 2^31 elements
  in 103.47 s and 2^33 in 631.76 s, the command's own memory at 3.02 and 3.04 GiB at its peak (measured). A first run
  of that script, at `dd62ee9`, measured 9.27 GB at 2^33: `tensor model-root` then read the whole file into memory
  after the commitment, to print its sizes. Fixed in `546f04b` (they are read through the mapping) and run again.
- **The exit test** (`scripts/m19-exit-test.sh`, `research/runs/M28-general.md`) passed again at `dd62ee9`, in
  3,125 s: every test of `crates/tensor` and `crates/tensor-host`; the 50 tamper cases, each refused natively and in
  the guest for its reason (which shows nothing about changes not tried); the full request in 2,020.1 s with the
  control at 19.812 s and no swap-out; its guest 238,288,559 PGU reported, 251,668,505 with the input rows (one tree a
  lookup argument, a piece of 2^25); the program the one `program.txt` records. Build A's programs and the slice's and
  the block's crates did not change.
- **What item 23 needs** is listed in section 15 of the note: integer semantics for the Llamas first, five
  operations as modules, the forms of GPT-2's operations that only GPT-2's are built in, the weights read through
  the mapped file in a request (`R`'s values laid out take 64 GiB at 2^33, derived, and the request's commands read
  the whole file), the context's bound, and one more program.

## 11 Dec 2026: Gemma 3 270M through the library (milestone M29; item 23, part 1)

Part 1 of the second stage of the maintainer's plan for build B, roadmap item 23, on the laptop, 0 GPU-hours
(`docs/07-stage4-build-b.md`, section 15). Gemma 3 270M is Google's model, released under the Gemma Terms of Use
(https://ai.google.dev/gemma/terms); `scripts/m10-setup.sh` downloads it, and whoever runs that script is bound by
them.

- **Built:** a second template of the library, `crates/tensor/model/src/rotary.rs`, for the decoders whose queries
  and keys are rotated, with `SPEC-0004`'s integers (`intgemma3-v1`), chosen by the description's semantics;
  GPT-2's template unchanged. Three modules more, `rmsnorm`, `rotation` and `gated`, and in the others the forms
  only GPT-2's were built in (grouped keys and values, a head's size apart from the width, no learned positions, no
  biases, the scaled embedding, the sliding window, the norms after each half block). Eight kinds of relation more,
  each evaluated by the verifier, the CPU prover and the card's passes (`crates/tensor-card`, kinds 14 to 21), the
  card's held to the CPU prover word for word by `tests/engine.rs` on the laptop's build. The witness held to
  `crates/gemma3` stage by stage, on three synthetic Gemma-shaped models and on Gemma 3 270M. 55 tamper cases for the
  template: the 34 of every model and 21 of the witness. Boxes larger than 2^24 entries are cut, which Gemma's head
  needs (2^18 by 640). One guest program for both templates, recorded again: 1,584,264 bytes, SHA-256 `820f66f2…`,
  key `0x00a589eb…`. Where `SPEC-0004` and section 3 of the note leave a layout open, the decisions are in a table of
  section 15. `crates/tensor/full` and `crates/tensor/verify` did not change.
- **The stop rule, measured** (`scripts/m29-gemma3.sh`, `research/runs/M29-gemma3.md`; `model/m29_gemma3.py`): the
  build of `72f5df1` and this one took turns on GPT-2 124M's request of 16 + 16 tokens, three times each: medians
  48.926 s and 47.585 s, 0.973 times; the guest's gas 116,884,419 and 116,736,285 PGU, 0.9987 times (derived): met.
  The six proofs are one file, byte for byte.
- **Gemma 3 270M:** `R` by streaming in 26.87 s, a peak of 3.64 GiB resident, 3.01 GiB footprint; its request of
  16 + 16 tokens at a piece of 2^22 in 95.575 s (the witness 2.605 s, the proof 92.970 s), 10.15 GiB of footprint,
  verified natively in 0.160 s; its guest 197,613,735 PGU reported, 206,181,308 with the input rows (one tree a
  lookup argument, a piece of 2^22); 54 tamper cases made and refused, natively and in the guest, each for its reason
  (which shows nothing about changes not tried). The 55th, the window's, needs a request longer than the window of
  512 positions: the synthetic models make it, in the tests.
- **The run at 2^27 swapped.** The same request at the full request's piece, for the lookups' memory, peaked at
  15.64 GiB of footprint, and the machine swapped 0.77 GiB during it, with the laptop's other programs open. Its time
  is not used; its footprint is. `model/m29_gemma3.py` first refused the run for that swap, and was then made to read
  that run for its memory only, and to expect 54 cases on this request, the window's left out by name.
- **The full request was not run.** Its peak, derived from GPT-2's full request and Gemma's short requests: 15.9 GiB
  of footprint and 23.3 GiB resident with the mapped files' pages, against 12.8 GiB the laptop left free with its
  other programs open. It fits only with them closed.
- **The exit test of the whole request** (`scripts/m19-exit-test.sh`, `research/runs/M29-general.md`) passed on its
  third run, at commit `677cdd5`: every test of `crates/tensor` and `crates/tensor-host`; GPT-2's full request in
  2,004.4 s (the witness 364.5 s, the proof 1,639.9 s), 106.1 times the control's 18.898 s, with no swap-out; its
  guest 238,090,098 PGU reported, 251,470,044 with the input rows; the request of 16 + 16 tokens in 46.66 s, its guest
  116,736,285 PGU; the 50 tamper cases refused, natively and in the guest, each for its reason. `model/m19_full.py`
  refused the first two runs for the machine's swap-outs, 2,212 pages of 16 KiB during the full request and 24,340
  during the control, with the laptop's other programs open; the third ran after a restart of the laptop.
- **Fidelity** is build A's, cited, not measured again: 95.85 % top-token agreement (`research/runs/M10-exit-test.md`).

## 11 Dec 2026: Llama 3.2 1B through the library (milestone M30; item 23, part 2)

Part 2 of the second stage of the maintainer's plan for build B, roadmap item 23, on the laptop, 0 GPU-hours
(`docs/07-stage4-build-b.md`, section 15). Llama 3.2 1B and Llama 3.1 8B are Meta's models, released under Meta's
Llama 3.2 and Llama 3.1 Community License Agreements; `scripts/m30-setup.sh` downloads them from Meta's repositories,
and whoever runs that script is bound by them. Only Llama 3.2 1B was converted and run.

- **Specified first:** `SPEC-0005` (Draft), the integer Llama 3, `intllama3-v1`, written on `SPEC-0004` where the two
  agree: the residual stream of `SPEC-0003`, a SiLU table, one pair of rotation tables by Llama 3's rule, an
  embedding tied to the head or not. Its converter, its NumPy forward pass, `crates/llama3` and `refint.py` agree on
  three synthetic models, two of them untied (`tests/fixtures/llama3-synth-*`).
- **Fidelity, measured before any module** (`SPEC-0005`, section 10; `research/runs/M30-llama3.md`): the integer
  Llama 3.2 1B's top token is the float model's at 1,025 of 1,058 positions of the 20 prompts, 96.88 %, the lowest
  prompt 88.00 %; its greedy replies of 16 tokens are the float model's on 15 of 20 prompts; 16 values clamped, all
  the activation's input.
- **Built:** the rotated template's second form, Llama 3's (`Sizes.form`), chosen by the description's semantics: the
  queries and keys as tensor-full's `Qkv` and the additions as tensor-full's `Resid`, both without a bias; no window,
  no norms after the half blocks, SiLU in the activation's column, `EMB_W` where the embedding is untied. Three kinds
  take Llama 3's constants (`GEmbed`, `NormEl`, `Rot`), with Gemma 3's M29's relations; the card's passes take them
  (`scripts/m20-local.sh` passed). 53 tamper cases for the form. `R`'s values read from the mapped weights file in a
  request, where the file is above 2^30 bytes (`R_VALUES` chooses otherwise), the proof the same bytes as with `R`
  laid out (`tests/mapped.rs`). The context's bound in the rotated template is M29's, below 2^30, with its reason
  written beside it; no line changed for it. One guest program, recorded again: 1,605,136 bytes, SHA-256
  `96491344…3e6c`, key `0x005cf6fa…ce56`.
- **The stop rule, measured** (`scripts/m30-llama3.sh`; `model/m30_llama3.py`): M29's build of `72f5df1` and this one
  took turns on GPT-2 124M's request of 16 + 16 tokens, three times each: medians 45.560 s and 45.702 s, 1.0031 times;
  the guest's gas 116,884,419 and 116,753,996 PGU, 0.9989 times (derived): met. The six proofs are one file, M29's.
- **Llama 3.2 1B:** `R` by streaming in 92.67 s, a peak of 4.54 GiB resident, 3.01 GiB footprint; its request of
  16 + 16 tokens at a piece of 2^22, `R`'s values from the mapped file, in 208.236 s (the witness 3.561 s, the proof
  204.675 s), 6.58 GiB of footprint, verified natively in 0.168 s; its guest 157,719,700 PGU reported, 166,789,071
  with the input rows (one tree a lookup argument, a piece of 2^22); 53 tamper cases made and refused, natively and in
  the guest, each for its reason (which shows nothing about changes not tried). No swap-out during the run.
- **`R` from the file against `R` laid out**, on Gemma 3 270M's request in the same run: one proof file; 5.59 GiB of
  footprint against 9.65 GiB, the difference `R`'s padded size, 4.00 GiB at 2^29 (derived).
- **The full request was not run.** Its peak, derived before Llama's request from GPT-2's full request, the rest grown
  with the cells: 18.9 GiB of footprint, against 15.4 GiB the laptop left free; derived from Llama's own short request,
  whose rest did not grow with its cells: 8.2 GiB. It would write 106 GiB of cells' files.
- **Two corrections.** The derivation of the short request made before it was run was high, 11.6 GiB with the cells
  mapped against 6.58 GiB measured with them in memory: it counted `R` laid out at its values, not its padded size, and
  grew the rest with the cells. And `crates/tensor-host/tests/gemma3.rs` did not compile after `Sizes` gained its form:
  the first run of the exit test stopped there; the test was fixed (`11ad3bf`) and the exit test run again.
- **The exit test of the whole request** (`scripts/m19-exit-test.sh`, `research/runs/M30-general.md`) passed on its
  second run, at commit `11ad3bf`: every test of `crates/tensor` and `crates/tensor-host`; GPT-2's full request in
  1,983.7 s (the witness 336.4 s, the proof 1,647.4 s), 101.5 times the control's 19.544 s, with no swap-out; its
  guest 238,103,750 PGU reported, 251,483,696 with the input rows; the request of 16 + 16 tokens in 48.20 s, its guest
  116,753,996 PGU; the 50 tamper cases refused, natively and in the guest, each for its reason.
- **Scripts held to their own records.** `model/m29_gemma3.py` holds M29's program after to the one M29's exit test
  ran (`research/runs/M29-general.md`), and `model/m30_llama3.py` M30's to M30's, where both had been held to
  `program.txt`, which records the last program only. Step 7 of `scripts/test-all.sh` looks for floating point in
  `crates/llama3` too.
- **The full requests are for a rented card** (the maintainer, 12 Dec 2026): Llama 3.2 1B's, like Gemma 3 270M's, is
  proved on a rented card after its short request on the laptop, as GPT-2 124M's was, and none is run on the laptop's
  CPU. The documents say so where they said that its derived peak did not fit the laptop; the README's bullet on other
  models names Llama 3.2 1B too.

## 12 Dec 2026: the benchmark's serving time of GPT-2 124M on an H200

- **What changed.** On 9 Dec 2026 the inference-proofs benchmark replaced the serving run its multiple for GPT-2 124M
  divides by: its run of 4 Dec 2026 served the model in bfloat16, 0.010218 GPU-seconds a reply; its run of 9 Dec 2026
  serves it in 32-bit floats, the precision of its release, 0.013806 (both asserted;
  `research/evidence/stage4-b-readings.md`, section 4, read at its commit `df031f53`). The new time is 1.351 times
  the old (derived, `model/m27_card.py`).
- **What it changes here.** `model/stage4_b.py` holds the new time (`SERVING_H200`, with its source once, which
  `model/m16_cards.py` and `model/m20_card.py` import) and the old (`SERVING_H200_BEFORE`), from which
  `model/m27_card.py` derives the replaced multiples. Every multiple over the benchmark's serving time is 1.351 times
  lower, for that reason alone: M27's 4,812 times (it was 6,501), M26's 5,827 (7,873), M25's 8,085 (10,923), M21's
  35,186 (47,538); the projections for the H200 too: M16's 2,037 (2,752), section 7's 11,118 (15,021) at the serving
  run's share, whose share for the goal is now 2.73 % (3.84 %), and 3,960 times (5,350) in the arithmetic of 8 Dec's
  plan. With every side padded the H200's projection is 18,641 times, under 20,000, where it was over: no figure of
  section 7 is over 20,000 in any form now, and `model/stage4_b.py --check` holds the sentences that say so. The
  figures it gave before stand in its `SUPERSEDED`.
- **What it does not change.** No proof was made again and no time measured again. The multiples over serving
  measured on the same machine (M25 to M27, in bfloat16) and over the serving time of M12's third machine (the
  L40S's) are as they were. Serving on the H200s of M25 to M27, in bfloat16, took 0.971 to 0.999 times the
  benchmark's serving time in 32-bit floats, where it took 1.312 to 1.350 times its run in bfloat16 (derived). The
  records keep the figures of their dates, and so does this log; `RESULTS.md` keeps its status of 9 Dec 2026
  unchanged, under a status of 12 Dec 2026.
- **The documents.** `README.md` (its table, its sentences and the figure of the stages, which `model/figures.py`
  writes), `INTEGRATION.md`, `RESULTS.md`, `docs/07-stage4-build-b.md`, `docs/05-open-questions.md`,
  `docs/06-sources.md`, `plan/ROADMAP.md`, `plan/DECISIONS.md`, `CHANGELOG.md`, `release/v0.2.0/NOTES.md` and
  `CLAUDE.md`; the tests of `model/m16_cards.py` and `model/m20_card.py` hold the new time.

## 12 Dec 2026: milestone M32, three models on one H200 (item 23, stage 2b)

- **What was run.** Set by the maintainer on 12 Dec 2026 to run before part 3 of item 23 (M31, Llama 3.1 8B). On one
  rented H200, one request of 512 + 512 tokens of GPT-2 124M, Gemma 3 270M and Llama 3.2 1B, proved with the card's
  passes and the program M30 recorded, SP1's compressed proof made on the card; then each model served on the same
  machine with vLLM 0.11.0; and GPT-2 124M's request proved again there with M27's build (commit `a7ec9be`). Before the
  rental, on the laptop: `tensor model-memory`, a census of the card engine's buffers (`model/m32_plan.py`, which also
  projected 2.30 GPU-hours), and the machine's commands rehearsed (`research/runs/M32-h200.md`, its first sections;
  the kit in commits `1cdcc3a` and `bf9099d`).
- **What was found** (`model/m32_h200.py`; one proof each; the multiples derived): the requests took 66.088 s, 121.051 s
  and 204.320 s with SP1's part, 4,900, 6,195 and 12,665 times a reply served on the same machine in bfloat16; GPT-2
  124M's 4,787 times the benchmark's serving time (asserted). Llama 3.2 1B's is above the goal of 10,000: its request
  took 3.092 times GPT-2 124M's, its reply 1.196 times as long to serve. Gemma 3 270M served more slowly than Llama
  3.2 1B, with the GPU 17.6 % in use on average; why was not looked into. Each card's peak was the laptop's census to
  within 1 MB; Gemma 3 270M's host peak, 65,795 MB, was 1,669 MB above the range derived before the run. Each card's
  proof of 16 + 16 tokens was the laptop's CPU prover's, byte for byte; every compressed proof VERIFIED on the machine
  and on the laptop; M27's proof VERIFIED at `a7ec9be` and was refused by this commit's verifier. M27's build took
  66.844 s on this machine, its tensor proof M27's file of 9 Dec 2026 byte for byte; the control was 0.962 times M27's
  machine's.
- **What failed.** GPT-2 124M served in 32-bit floats stopped at its first level, before any reply was timed: torch
  2.8.0's compiler, under vLLM 0.11.0, refused a block size ("'XBLOCK' too large"). Nothing was changed on the machine;
  every multiple of M32 is over serving in bfloat16. Two machines were given back before any step: the first for a
  route from the laptop below the helper's floor, the second for an SSH server that refused the route test's
  connections.
- **GPU-hours**: 1.885 for the three machines, of the cap of 3 (derived from the MACHINE lines; not a billed figure).
- **What it does not change.** No guest program changed; GPT-2 124M's row in `README.md` stays M27's proof. The
  tamper cases were not run on these proofs. No security claim.
- **The documents.** `research/runs/M32-h200.md` (its run's sections added, no earlier heading changed),
  `model/m32_h200.py` with `tests/stage4/test_m32_h200.py` (in `scripts/m20-local.sh`, step 3, and step 1 of
  `scripts/test-all.sh`), `model/public.py` (it holds the new figures of `README.md` and `INTEGRATION.md`),
  `README.md` (build B's rows of Gemma 3 270M and Llama 3.2 1B), `INTEGRATION.md`, `RESULTS.md`, `BUILDING.md`,
  `docs/07-stage4-build-b.md`, `plan/ROADMAP.md`, `CHANGELOG.md` and `CLAUDE.md`.

## 13 Dec 2026: build B's soundness terms

- **What was done.** Every error term of build B's tensor proof listed for the full request (512 + 512 tokens) of
  GPT-2 124M, Gemma 3 270M and Llama 3.2 1B, as the program recorded on 11 Dec 2026 runs it, with its formula, its
  parameters and its basis (`research/soundness-terms-build-b.md`), computed by `model/soundness_b.py` (in step 1 of
  `scripts/test-all.sh`, with `--check`) from a census of each model's statement made by a program outside the
  repository (its source in the note). The formulas are soundcalc's (the Ethereum Foundation's calculator, commit
  `aa654545`) in its unique-decoding regime, and LogUp's. No code of the proof changed.
- **What was found.** Build B's verifier asks for no proof of work anywhere. On each model five terms are weaker than
  2^-100: the queries of each opening, 2^-84.25 (203 queries are SP1's count, which assumes 16 bits of grinding); the
  lookups' fingerprint, 2^-91.65, 2^-91.38 and 2^-90.07; the columns' combination of each opening, 2^-97.63 to
  2^-99.37, under 100 because a challenge is drawn on q^4 of the p^2 values (review F6). Grinding before the queries,
  or 241 queries, mends only the first; with 16 bits before each opening's queries, 16 before the lookups'
  challenges and three words a coordinate of a challenge, the largest term is 2^-100.25 for every model (derived).
  Every term is conjectured as a bound of this protocol: no proof of it has been written, and the step to a proof
  file rests on one idealised model, SHA-256 a random oracle and SP1's Poseidon2 permutation a random permutation,
  against a classical prover. SP1's own part is asserted: its code sets its queries for a target of 100 bits, with
  16 bits of grinding, and states no figure for its other rounds.
- **The benchmark's rules** (`STANDARD.md` at `b1522422`): the bound read is the one for the verifier the row runs; a
  conjectured bound with a term under 100 grades Integrity Not met; with every term at 100 or more, Partly met at
  best, naming each failing condition. A stated bound does not move the row's position (section 9).
- **After an outside reading** (the same day: a reader in a fresh context, given the note, the script and the code,
  not the reasoning behind them): the zero-checks' formula printed in full; the largest term named as such; the basis
  without "proved"; one idealised model for the step to a proof file, against a classical prover; SP1's target as its
  code uses it, to set its queries; the benchmark's facts quoted in full and the grade made conditional on the
  verifier the row runs; the models' licences. The census was made again at each number of exceptions a proof may
  name, 2^0 to 2^20, at the same commit, and each term is taken at its largest over them: for every term, model and
  way, that is at 2^20, so no term changed.

## 13 Dec 2026: milestone M33, every challenge from three words and proofs of work of 16 bits (item 5, build B)

- **What was run.** Set by the maintainer on 13 Dec 2026, before release v0.2.0 and the benchmark's fresh run, after
  `research/soundness-terms-build-b.md` found five of the tensor proof's terms weaker than 2^-100 on its formulas,
  which are conjectured as bounds of this protocol. Built (commit `19149d2`): each coordinate of a challenge drawn
  from three words of the transcript; a proof of work of 16 bits before the lookups' challenges and before each
  opening's queries, in the verifier, the CPU prover and the card's passes; three tamper cases; the proof's version 7;
  the whole request's guest program recorded again. On the laptop's CPU, `scripts/m33-fix.sh`: GPT-2 124M's request of
  16 + 16 tokens three times with each of three builds, the build before (`61a87bc`), M33's, and the other way of the
  queries' term, 241 queries without the proofs of work before them; then Gemma 3 270M's and Llama 3.2 1B's requests
  and tamper cases with M33's build (`research/runs/M33-fix.md`). Then the exit test of the whole request,
  `scripts/m19-exit-test.sh` (`research/runs/M33-general.md`).
- **What was found** (`model/m33_fix.py`, `model/m19_full.py`; the ratios derived): with M33's build, GPT-2 124M's
  request took 0.9999 times the build before's median time and 1.0034 times its guest's gas, the stop rule met; with
  241 queries, 0.9906 times the time, 1.1509 times the proof's size and 1.0452 times the gas, so the proofs of work
  were built. The build before's proofs were M30's file byte for byte. A proof's three searches took 0.016 to 0.017 s.
  Gemma 3 270M's and Llama 3.2 1B's requests were proved and verified, natively and in SP1's executor, and their 57
  and 56 tamper cases refused, each for its reason. The exit test of the whole request passed with the new program:
  GPT-2 124M's full request on the laptop's CPU in 2,037.4 s, 94.2 times the control, its guest 240,764,367 PGU in the
  form of one tree a lookup argument at a piece of 2^25; its 53 tamper cases refused, four of them now at the lookups'
  proof of work, which the verifier checks before those challenges.
- **What went otherwise.** The laptop's other programs were open during `scripts/m33-fix.sh`: Gemma 3 270M's request
  swapped out 14,700 pages, so its time is no figure to compare. `model/m33_fix.py` was changed while the run went on,
  before its last step: it reports a swap during Gemma 3 270M's or Llama 3.2 1B's request, where it refused it; GPT-2
  124M's nine timed runs swapped nothing, and the rule for them is unchanged.
- **The laptop's full test.** `scripts/test-all.sh` in its full form, last recorded as passed at M7 (24 Nov 2026),
  stopped three times on checks of build A's exit tests that had not followed changes made before M33: the M2, M3 and
  M7 exit tests read the line `RESULT` as it was before M12, which added `requests=1` at its end (`25acaff`); the M4
  exit test's control looked for its program's run in the records of M3 and M7, and the program of `crates/verifier`
  since M12 has its runs in M12's record, whose cycles and gas the control executed to the last digit (`8834707`); the
  M10 exit test read one of the two forms in which `scripts/m10-setup.sh` pins the model's files since M11, and with
  Google's own files, which this laptop has had since 11 Dec 2026, it found Google's `tokenizer.json` not pinned
  although its SHA-256 is the one pinned (`727c228`). Each check still refuses what it refused before; no program,
  record or figure changed. Steps 1 to 16 then passed in one run at `8834707`, and steps 17 to 22, run as the script
  runs them, at `727c228`, which changes the M10 exit test only. In that run the M19 exit test proved and verified
  GPT-2 124M's full request and refused its 53 tamper cases, but `model/m19_full.py` refused the run: the machine
  swapped out 31,014 pages during the full request, the laptop's other programs open. Run again alone at the same
  commit, it passed with nothing swapped out; that run is a test, not a record (the exit test's record is
  `research/runs/M33-general.md`).
- **GPU-hours**: 0. For the proofs of this program on a card (item 4, which waits for the maintainer's go), `python3
  -I model/m32_plan.py --again` projects M32's run again from its own steps, without M27's build and with GPT-2 124M's
  try in 32-bit floats assumed: 1.89 GPU-hours, of which GPT-2 124M 0.94, Gemma 3 270M 0.26, Llama 3.2 1B 0.27 and the
  machine 0.42 (projected).
- **What it changes.** The whole request's guest program (`program.txt`: 1,609,104 bytes, SHA-256 `cfcd7e44…6052`).
  The verifier of `main` refuses M30's proofs, M32's among them, which verify at commit `61a87bc`, and M27's, which
  verify at `a7ec9be`. `release/v0.2.0/NOTES.md` recommends tagging M33's program, which needs a proof of it on a GPU
  first; the tag is the maintainer's. No bound is stated, and no security claim: the terms are conjectured.
- **The documents.** `research/runs/M33-fix.md` and `research/runs/M33-general.md`, `model/m33_fix.py` with
  `tests/stage4/test_m33_fix.py` (in step 9 of `scripts/test-all.sh`), `scripts/m33-fix.sh`, `model/m32_plan.py`
  (`--again`) with `tests/stage4/test_m32_plan.py`, `RESULTS.md`, `BUILDING.md`, `docs/07-stage4-build-b.md` (section
  16), `plan/ROADMAP.md`, `CHANGELOG.md`, `CLAUDE.md`, `crates/README.md`, `programs/README.md` and
  `release/v0.2.0/NOTES.md`.

## 13 Dec 2026: a draft of build B's conjectured soundness bound, for the maintainer's decision (P-12)

- **What was done.** Set by the maintainer on 13 Dec 2026: one expression with every term of the tensor proof as 2^-t,
  with its basis, its unit, its adversary, its parameters and SP1's part as SP1 6.10.0's code states it, for the
  program recorded at milestone M33 (`research/soundness-bound-build-b.md`, derived by `model/soundness_bound_b.py`
  from the terms of `research/soundness-terms-build-b.md`), and a draft of D-026 (`plan/DECISIONS.md`, P-12). The
  census of the terms note was made again with the crates of M33's commit, at each number of exceptions a proof may
  name: its 63 lines are the note's, line for line.
- **An outside reading.** One reader in a fresh context, given the draft, the two scripts, the code, SP1's source and
  the benchmark's rules but not the reasoning behind them, made 17 points; each was checked here against the code or
  the source, each held, and each was mended (the draft's section 7).
- **Not in force.** Nothing in `README.md`, `SECURITY.md`, `INTEGRATION.md`, `RESULTS.md` or `docs/` quotes the draft,
  and the rule "No security claim" stands until the maintainer decides. Its terms are conjectured.
- **GPU-hours**: 0.

## 13 Dec 2026: milestone M34, GPT-2 124M on one H200 with M33's program (item 5, build B)

- **What was run.** Set by the maintainer on 13 Dec 2026, after M33: GPT-2 124M alone on one rented H200, its full
  request of 512 + 512 tokens proved with the program M33 recorded and the card's passes, the first proof of that
  program on a GPU, then GPT-2 124M served on the same machine in 32-bit floats, the way of the inference-proofs
  benchmark (its `STANDARD.md` at commit `b1522422`, section 4.5: vLLM from its image, the engine's defaults and four
  options, its ladder of concurrency). The kit (commits `04a1cf4` and `7166de1`): `scripts/m34-gpu.sh`, which runs
  `scripts/m20-gpu.sh` with the card's check on GPT-2's tests alone (`--check gpt2`, the maintainer's choice), fetches
  GPT-2 124M's files, pulls the benchmark's image by its digest and serves the ladder with `scripts/serve-ladder.py`;
  `model/m32_plan.py --m34`, its estimate; `tests/m20/test_m34.py`. The run started on the machine at 12:32:59 (UTC),
  detached from the laptop, and its last line came at 13:01:19 (`research/runs/M34-h200.md`).
- **The estimate.** 0.81 GPU-hours projected from M32's own steps, 0.36 had the run stopped at the card's check
  (`model/m32_plan.py --m34`); the maintainer set a cap of 2, every machine counted, and accepted the estimate before
  the rental. Used: 0.549 for the one machine (derived from its MACHINE line).
- **What was found** (`model/m34_h200.py`; the ratios and multiples derived): the request in 66.556 s with SP1's part
  (39.508 s the witness and the proof, 27.048 s SP1's compressed proof), served in 0.013596 GPU-seconds a reply in
  32-bit floats at full load, 512 requests at once: 4,895 times that serving, and 4,821 times the benchmark's serving
  time, 0.013806 GPU-seconds, which is asserted. One proof: no spread is known. Beside M32's GPT-2 124M on another
  H200, the controls' ratio 1.024, and the request 0.984 times M32's over it: within 5 %. The proof, 1,276,795 bytes,
  VERIFIED on the machine and on the laptop with the verifier of `main` and GPT-2 124M's description; the claim
  accepted, its reply the integer model's; the claim M32's byte for byte, the tensor proof 24 bytes more, the three
  nonces. The guest's gas on the laptop: 151,637,942 PGU, SP1's report, one tree a lookup argument at a piece of 2^28,
  1.004 times M32's. The card's check passed GPT-2's tests in 415 s, 417 s projected. The card's peak was 33,417 MB.
- **What went otherwise.** The ladder's top rung, 2,048 requests at once, did not run: vLLM 0.32.0 takes at most
  1,024 prompts in one completions request (`VLLM_MAX_COMPLETION_PROMPTS`, `vllm/envs.py` at commit `5df63a72`), and
  `scripts/serve-ladder.py` sends each batch as one request, as the benchmark's adapter does, so the batch of 2,048 was
  refused at once, HTTP 400. The serving time is the standard's rule over the rungs 1 to 1,024: the rate rose to 73.55
  replies a second at 512 and was 73.32 at 1,024, so its full load is below the last rung that ran. The benchmark's
  adapter, too, goes on after a step that fails. Splitting a batch of more than 1,024 prompts into several requests
  sent at once would run that rung; it is not made. The image needed `VLLM_ENABLE_CUDA_COMPATIBILITY=1` on the
  machine's driver (570.211.01, CUDA 12.8; the image's CUDA is 13.0.2), a deviation from the benchmark's engine named
  in the record. This run's engine reported room for 1,809.17 requests at once where the benchmark's README gives
  3,624.86 for GPT-2 124M on one H200; why was not looked into.
- **The release draft.** `release/v0.2.0/` now names this proof (SHA-256 `492416aa…a4c0`) and the program of M33.
  `scripts/verify-release-b.sh` passes GPT-2 124M's description to every call, adds the case of the proof read against
  another model's description (`REFUSED description`), and its changed public values are now a bit of the
  description's SHA-256, where they were a size (`tests/release/change.py`): ten cases, nine of them changed. Run on
  this proof under the release's name, it printed `BUILD B'S PROOF VERIFIED, 9 CHANGED CASES REFUSED`, each for its
  reason. M27's proof, which the draft named until this day, verifies at commit `a7ec9be` with that commit's script.
- **What it changes.** No program, no record of another milestone. The README's row of GPT-2 124M with build B, its
  figure of stages and the operator's section of build B (`INTEGRATION.md`) are this proof since, through
  `model/public.py`, which reads it with `model/m34_h200.py`; Gemma 3 270M's and Llama 3.2 1B's rows stay M32's, of
  M30's program. No tamper case was tried on this proof. No bound is stated, and no security claim.
- **The documents.** `research/runs/M34-h200.md`, `model/m34_h200.py` with `tests/stage4/test_m34_h200.py` (in step 1
  of `scripts/test-all.sh` and in `scripts/m20-local.sh`), `model/public.py`, `model/figures.py` and
  `docs/figures/stages.svg`, `scripts/verify-release-b.sh` with `tests/release/`, `release/README.md`,
  `release/v0.2.0/NOTES.md` and `SHA256SUMS`, `README.md`, `INTEGRATION.md`, `RESULTS.md`,
  `docs/07-stage4-build-b.md` (section 16), `plan/ROADMAP.md`, `CHANGELOG.md`, `BUILDING.md`, `CLAUDE.md` and
  `crates/README.md`.

## 14 Dec 2026: the clean-up before v0.2.0

- **Why.** Before the release `v0.2.0`, `main` is made clean and current for a first-time reader: old material is
  moved off it, never lost; the roadmap is set out again; the README is rewritten short. Nothing of build B's prover,
  verifier or guest program changes, and no GPU was used (0 GPU-hours).
- **Removed from `main`.** Every file below is in the history: the last commit of `main` that holds them all is
  `cc8f146`, the merge of pull request #55. No history was rewritten, no record was changed, and no file that a record
  links to was renamed. 63 files:
  - `spike/m0/` (15 files), the toolchain spike of M0, and `spike/m14/` (19 files), the pieces of a proof verifier
    measured in SP1's guest for M14;
  - `patches/sp1-gpu-server-v6.10.0-permit.patch`, M12's patch to SP1's GPU server (`NOTICE` says where it is);
  - 27 scripts: the exit tests of the first design's finished milestones, `scripts/m0-exit-test.sh`,
    `m2-exit-test.sh`, `m3-exit-test.sh`, `m4-exit-test.sh`, `m5-exit-test.sh` (part A of M5), `m7-exit-test.sh`,
    `m10-exit-test.sh` (part A of M10), `m12-exit-test.sh` (part A of M12) and `m14-exit-test.sh`; their further
    runs, `m0-extra-runs.sh`, `m2-extra-runs.sh`, `m3-extra-runs.sh`, `m7-runs.sh`, `m7-keccak.sh`, `m12-runs.sh`
    and `m13-runs.sh`; the rented machines' drivers of M9, M10 and M12, `m9-gpu-runs.sh`, `m10-gpu-runs.sh`,
    `m12-bundle.sh`, `m12-gpu-all.sh`, `m12-gpu-server-build.sh`, `m12-patch-check.sh` and `m12-verify.sh`; part B
    of M5's verification and its guard, `m5-gpu-verify.sh` and `m5-guard.sh`; `m18-exit-test.sh`, which ran at M18's
    commit only; and `verify-release.sh`, which verifies the two proofs of `v0.1.0` at the tag;
  - `tests/m5/change.py`, and the tests of the removed scripts in `tests/m5/test_scripts.py`, which keeps those of
    `scripts/m5-gpu-setup.sh` and `scripts/m5-gpu-run.sh` (614 lines where it had 1,416).
- **Kept, though it looks old.** The first design's crates (`crates/guest`, `guest-gemma3`, `sp1`, `host`, `check`,
  `verifier`, `verifier-gemma3`), its two programs under `programs/`, and `scripts/m5-bundle.sh`, `m5-gpu-setup.sh`
  and `m5-gpu-run.sh`: build B's run on a card (`scripts/m20-gpu.sh`, step 2) makes SP1's set-up with them and takes
  SP1's smallest proof of the first design's guest as the machine's control, and `scripts/fidelity-gate.py` runs the
  integer GPT-2 of `crates/host`. The kit of roadmap item 13 (`crates/tensor-gpu`, `scripts/m16-*.sh`): the kit of
  items 14 and 15 reads its list of paths, and `crates/tensor-card` includes its headers. `scripts/m1-exit-test.sh`:
  the reference implementations bit for bit on GPT-2 124M, with the fidelity report. Every record under
  `research/runs/`, every script under `model/`, which derive the records' figures, the specs, the descriptions, the
  release notes, the blog and the explainer of `docs/`, which the project's pages serve.
- **What changed with it.** `scripts/test-all.sh` has 13 steps where it had 22: no spike in steps 3 and 4, and the
  exit tests of M1, M15, M17 and M19 are steps 10 to 13, which `--quick` skips. The CI workflow lost its step and
  caches of the spikes. `scripts/m16-paths.sh` no longer leaves the removed paths out of the bundle of M5, which
  refuses a path that is not tracked. The top-level workspace no longer excludes `spike`. The comments and messages
  of the tests, the model scripts and the kit's scripts that name a removed file say where it is, and so do
  `BUILDING.md`, `CLAUDE.md`, `crates/README.md`, `tests/README.md`, `release/README.md`, `INTEGRATION.md`,
  `ADDING-A-MODEL.md`, `NOTICE`, `plan/ARCHITECTURE.md`, `plan/ROADMAP.md`, `docs/06-sources.md` and the tables of
  tests of `SPEC-0002`, `SPEC-0003` and `SPEC-0004`. `BUILDING.md`, "Verify the published proofs", gives build B's
  proof first and the commands of `v0.1.0` at its tag. The comments of `crates/tensor/verify`, `crates/tensor-guest`
  and `crates/tensor-host` that name `spike/m14` are as they were: a change in `crates/tensor/verify` changes build
  B's recorded program, and one in `crates/tensor-guest` the slice's program and its tamper cases' lines.
- **Size.** Code lines by language, cloc 2.08 (`cloc --git cc8f146` before, `cloc --vcs=git` after this change):
  Rust 47,263 to 44,246, Python 28,405 to 27,773, shell 6,996 to 4,107; CUDA 3,363, C/C++ headers 459 and C++ 407
  unchanged. Files tracked by git: 815 to 752.
- **The stages numbered anew** (`plan/DECISIONS.md`, D-027, taken by the maintainer this day). The inner-product
  precompile, stage 3 until this day, is dropped; build B, "stage 4, option B" until this day, is stage 3, done with
  M33 and M34; stage 4 is the next goal, in four items, each with an exit test: a, 1,000x for GPT-2 124M's full
  request; b, about 100 models through the general prover, Llama 3.1 8B first; c, a test environment in one container
  image, a proposal; d, larger models. Their stop rules and caps are the maintainer's to set when each starts, 0
  GPU-hours until then. `plan/ROADMAP.md` is set out again: the stages and stage 4 under "Now", with the release
  `v0.2.0` first; "Next" and "Later" as they were but for item 2, with dated notes; item 2 under "Dropped"; the items
  that stood under "Now" until this day, and the reviews of its top, moved unchanged under "Done" and to the end, two
  parts of them not done (the release, and Llama 3.1 8B, which opens item b). The README's table of stages,
  `RESULTS.md`'s status, `CHANGELOG.md`'s v0.2.0 and a line under the title of `docs/07-stage4-build-b.md` follow;
  the records keep the numbering of their dates, and no file is renamed.
- **D-026 taken**, as drafted on 13 Dec 2026: build B states one conjectured bound, on a heuristic basis and with no
  written argument for its protocol as composed. `SECURITY.md` says so in D-026's sentence and quotes the bound once,
  with its basis, unit, adversary and SP1's part; `CLAUDE.md`'s rule names it as its one exception; the draft notes of
  `v0.2.0`, the status of `research/soundness-bound-build-b.md` and the docstring of `model/soundness_bound_b.py`
  follow. No figure changed (`python3 -I model/soundness_bound_b.py --check`). It is not a security claim.
- **The README rewritten** (`plan/DECISIONS.md`, D-028). It is cut to the current design, in short sections: what it
  is; what a proof states and does not; build B's figures of the three models, each with its record (GPT-2 124M's of
  M34, Gemma 3 270M's and Llama 3.2 1B's of M32, and Llama 3.2 1B's fidelity, 96.88 %, from M30's record); one command
  that checks the published proof; build and test; the roadmap in five lines; how to contribute; the grades; the
  models' terms; credit and licence. What it held besides was moved, not deleted: the first design's rows, the target
  sentence and the stages' figures to `RESULTS.md`; "How it works", with its two figures, to `docs/02-designs.md`; the
  sizes, digests and times of `v0.1.0`'s proofs to `BUILDING.md`; the story's other provers and spot checks were
  already in `docs/03-prior-art.md` and `INTEGRATION.md`. `model/public.py` holds each moved figure where it went, and
  Llama 3.2 1B's fidelity in the README and `INTEGRATION.md`; `model/figures.py` draws the same four files, which the
  blog shows. `INTEGRATION.md` and `ADDING-A-MODEL.md` lead with build B, the first design after it; `CONTRIBUTING.md`
  asks for a review of build B's checks and bound first. The documents that named build B "of Stage 4" say it is
  stage 3 since this day, and the headings and file names stay. No figure changed.
- **Size after the three changes**, cloc 2.08 (`cloc --vcs=git`): Rust 44,246, Python 27,777, shell 4,107, CUDA
  3,363, C/C++ headers 459, C++ 407, Markdown 81,409. Files tracked by git: 752, against 815 at `cc8f146`.

## 15 Dec 2026: one command for a session of requests, and the replies written in parallel

- **`tensor card-session WEIGHTS PIECE OUTDIR cuda|cpu REQUEST...`** (`crates/tensor-host/src/card.rs`,
  `INTEGRATION.md`, "A session of requests"). It loads the description, the weights file, `R`'s values and the saved
  `R` once, warms the card once, starts SP1's prover and sets up the key once, then proves the requests one after
  another: each tensor proof with the same function as `card-prove` (`prove_request`), each SP1 proof with the same
  function as `card-sp1-prove` (`sp1_one`), each file written under a temporary name and renamed, and the line
  `card_session_request index=K` after request K's three files. `card-prove` and `card-sp1-prove` stay, and write
  their files the same way. Nothing under the guests' crates changed: the recorded program is the same file
  (`tests/program.rs`).
- **Held on the laptop** (measured, Apple M-series, 14 cores, 24 GB, the host's build of the card's passes):
  - GPT-2 124M, `tests/requests/gpt2-16x16.txt` at a piece of 2^22: the session's tensor proof and claim are the same
    bytes as `card-prove`'s (SHA-256 of the proof `09cd887f21a573680a3eb41bb311ce36b090873e65579221677e9e5ff08bf4ce`),
    `R` read from the saved tree, `96361072…7777`. SP1's CPU prover did not fit in 24 GB for this guest: the process
    was stopped by the system, in the session and alone, so GPT-2's SP1 step was not run here.
  - synth-b, three requests of 8 + 8 tokens, `tests/session.rs` (ignored by default): each tensor proof and claim of
    the session equal to `card-prove`'s, and each of the six SP1 proofs (three of the session, three of
    `card-sp1-prove`) accepted by `card-sp1-verify` with the claim, `C` and the description's SHA-256 as public
    values; 2,622 s with one SP1 worker of each kind, 16.6 GB resident. With SP1's default workers it was stopped
    for memory.
- **Writing a session's replies in parallel** (`INTEGRATION.md`, "Writing the replies"). Five replies of 512 tokens
  to five prompts of 512 tokens with GPT-2 124M, `tensor model-request`, written one after another and then all five
  at once: equal byte for byte, 29 s and 5 s on the laptop (measured, one run). The five are also equal, but for the
  comment line that names the token file's path, to the replies a rented H200 wrote to the same prompts with the same
  weights file on 14 Dec 2026.

## 15 Dec 2026: milestone M35, a session of five requests on one H200 through the benchmark's harness; the release v0.2.0

- **The run.** One rented H200 with 16 CPUs, 0.728 GPU-hours of a cap of 1 decided by the maintainer before the
  rental (derived). The image of the adapter on a fork of the inference-proofs benchmark's repository
  (`systems/zkvm-inference` at `d5d8de30`, pinned at `9cde090`) was built on the machine with the benchmark's build
  command, and its harness ran a session of five requests of 512 + 512 tokens of GPT-2 124M: the replies written at
  once, the five proved in one `tensor card-session` built for x86-64-v4. The prove call took 387.977 s, of which
  17.705 s were the replies (measured): 74.054 s of proving a reply, 5,364 times the benchmark's serving time
  (asserted) and 5,581 times serving measured on the same machine in 32-bit floats, 0.013269 GPU-seconds (derived by
  `model/m35_h200.py`). Request 0 proved again by the x86-64-v3 and x86-64-v4 builds gave the session's tensor proof,
  byte for byte, in 31.480 s and 27.850 s. Five proofs VERIFIED in the image with no GPU and no network and on the
  laptop; C1 to C3 and P1's three proofs refused; the replies those of the run of 14 Dec 2026. A refused case shows
  that this change was refused, and nothing about changes that were not tried.
- **The documents.** `research/runs/M35-h200.md`, `model/m35_h200.py` with `tests/stage4/test_m35_h200.py` (in steps
  1 and 9 of `scripts/test-all.sh`). The README's row of GPT-2 124M is M35's: 74.1 s a reply in a session of five,
  5,364x, and 5,581x over serving on the same machine, where it was M34's 66.6 s, 4,821x and 4,895x; its notes say
  what each row's time holds. `model/public.py` holds the new row (`m35_lines`); M34's figures stay in
  `INTEGRATION.md`, `RESULTS.md` and the release's notes, of its proof, the release's asset.
- **Wording B (D-029).** "Build B's stated soundness level is this conjectured bound: its basis is heuristic, and no
  written argument yet covers its protocol as composed." It replaces D-026's sentence in `SECURITY.md`, stands in the
  README and the release's notes, and `CLAUDE.md`'s rule quotes it. No grade changes.
- **The release.** `release/v0.2.0/NOTES.md` rewritten as the release's page: what is new since version 1, the speed,
  integrity and trust, how it was tested, the machine, the proof and how to check it, with links at the tag. The
  documents that called `v0.2.0` a draft name it as the release; the tag is the maintainer's.

## 17 Dec 2026: milestone M36, the trees and the witness on the card

- **What changed.** The commitments' Merkle trees, with SP1's Poseidon2 (`CARD_TREES=card`), and GPT-2 124M's
  witness, a block at a time (`CARD_WITNESS=card`), can be made on the card (`docs/07-stage4-build-b.md`, section 17).
  Both are off by default. Nothing under the guests' crates changed: the recorded program is the same file. The
  constants of SP1's permutation are read from SP1's crate when the program runs
  (`research/evidence/sp1-findings.md`, H25); none is written here.
- **Held on the laptop** (the host's build of the card's passes):
  - the tensor proof of a request of 16 + 16 tokens, the trees by the CPUs and by the table, the same bytes: GPT-2
    124M (SHA-256 `09cd887f21a573680a3eb41bb311ce36b090873e65579221677e9e5ff08bf4ce`, the hash of 15 Dec 2026),
    Gemma 3 270M and Llama 3.2 1B;
  - GPT-2 124M's witness by the table, every segment of cells and every product's output the CPUs', at 16 + 16 and at
    512 + 512 tokens;
  - `tests/engine.rs` of `crates/tensor-card`: whole proofs, the CPU prover's word for word.
- **On one L40S** (`research/runs/M36-card.md`): the card's checks passed but one, which was cut off before its last
  test ended; request 0 of M35's session proved both ways, one proof, 25.979 s with the switches on and 40.495 s off
  (measured, without SP1's step). A first machine was given back after 4 minutes because the upload to it was slow.
- **On one H200** (`research/runs/M36-h200.md`): M35's five requests of 512 + 512 tokens in one session took
  261.866 s with the switches on and 364.847 s off (measured), 52.373 s and 72.969 s a reply: 3,794 times the
  benchmark's serving time (asserted) and 3,869 times serving measured on the same machine in 32-bit floats,
  0.013538 GPU-seconds (derived by `model/m36_h200.py`). The witness went from 13.480 s to 2.356 s and the trees from
  8.215 s to 0.717 s, the means of five. The ten tensor proofs are M35's five, twice, byte for byte; the ten SP1
  proofs VERIFIED on the laptop, and four changed cases of one refused. A refused case shows that this change was
  refused, and nothing about changes that were not tried.
- **Found on the way.** A test that cut trees into pieces of eight leaves was fast on the laptop and took most of the
  card's time in calls: a piece of that test is 64 leaves on a card. The whole proofs' check still takes more than 25
  minutes on an L40S.
- **The documents.** `model/m36_h200.py` with `tests/stage4/test_m36_h200.py` (steps 1 and 9 of
  `scripts/test-all.sh`); the README's row of GPT-2 124M stays M35's, the figure through the benchmark's harness.
- 1.894 GPU-hours: 0.507 on the H200, 1.387 on the L40S (derived; the caps were 1.5 and 3).

## 17 Dec 2026: the release v0.2.0 checked in a fresh clone; the benchmark merged the adapter (item 6)

- **The release.** In a fresh clone at the tag `v0.2.0` (commit `cc176ff`), `scripts/verify-release-b.sh` downloaded
  the proof of the release, whose SHA-256 is that of `release/v0.2.0/SHA256SUMS` (`492416aa…a4c0`), and printed
  `BUILD B'S PROOF VERIFIED, 9 CHANGED CASES REFUSED` on the laptop (measured). A refused case shows that this change
  was refused, and nothing about changes that were not tried. `plan/ROADMAP.md` marks the release done, and
  `BUILDING.md` and `INTEGRATION.md`, which still said it was not made, name it.
- **The adapter.** The inference-proofs benchmark merged `systems/zkvm-inference` on 16 Dec 2026 (its pull requests
  #484 and #489) and ran three sessions of GPT-2 124M's full request through it on one H200 at this repository's
  commit `cc176ff`: 66.39 s of GPU time to prove a reply, 4,809 times its serving time (the benchmark's figures,
  asserted: `web/app/data/ip.json` at its commit `353ee63c`, read 17 Dec 2026). Item 6 is done; its GPU-hours cap of
  4 was used by M35's run alone, 0.728 (derived).
- **The first design's plan** (`plan/ARCHITECTURE.md`) says at its top that it describes the first design and points
  to `docs/07-stage4-build-b.md` for build B; its "Data flow", which the guests' comments cite, is unchanged.

## 16 and 17 Dec 2026: milestone M31, Llama 3.1 8B on a rented CPU machine (item 4b)

- **Why a rented CPU machine.** The maintainer chose it instead of the laptop and its 24 GiB, so that the float model,
  about 32 GB in float32, loads whole, the tamper cases run faster, and the full request's memory is measured rather
  than derived: 96 cores, 755 GiB of memory, no GPU used (its three cards idle), 12.47 machine-hours, 0 GPU-hours
  (derived by `model/m31_llama3_8b.py`). Llama 3.1 8B is Meta's model, released under Meta's Llama 3.1 Community License
  Agreement; `scripts/m30-setup.sh` downloads it from Meta's repository, and whoever runs that script is bound by it.
  Its files were copied from the laptop, each held to what Hugging Face publishes for the pinned revision; no token went
  to the machine.
- **Its integers.** M30's converter, unchanged, made the weights file, 8,038,383,436 bytes, the size `SPEC-0005`
  gives (measured; derived). Fidelity, by `SPEC-0005`'s section 10: 1,037 of 1,058 positions, 98.02 %, where Llama 3.2
  1B's is 96.88 %; the lowest prompt 94.00 %; greedy replies identical on 16 of 20; the activation's input clamped 84
  times and the residual stream 3 times (counts measured, percentages derived). `crates/llama3`'s greedy replies
  match the float model's as the NumPy model's do on every prompt, and are the same token for token on the 16 where
  both are the float model's (measured; a new stage, `agree`).
- **The program** is the one M33 recorded: nothing under the guest's or the prover's folders changed. The whole
  request's guest built from source on this Linux machine was another file (1,609,120 bytes); the tracked file was
  used, and `tensor model-program` printed the recorded program, as in M34.
- **Its request of 16 + 16 tokens**, at a piece of 2^22 with `R`'s values read from the mapped weights file, on the
  machine's 184 threads: `R` by streaming at 2^33 committed in 2,289.3 s and saved, 1,073,742,136 bytes; the proof
  made in 4,309.1 s, 12,253,144 bytes, at a peak of 22,587 MB resident, its own pages at most 14,678 MB, where the
  census counts 73,370 MB for the card's prover at the same length and piece; verified natively in 0.488 s; the guest
  in SP1's executor accepted it, 405,546,424 PGU with the input rows (388,544,419 reported), in the form of one tree a
  lookup argument, at 2^22 (measured; with the input rows derived). The times are of the machine's CPUs and predict
  no GPU; the gas is SP1's executor's estimate, not a proving time.
- **Its tamper cases, on the laptop.** On the machine the step was stopped after 9,375.6 s, past its honest proof: each
  case that changes the witness makes a whole proof again, about 23.5 hours more there at Llama 3.2 1B's ratio of its
  cases to its proof (projected; M33's two times on the laptop). The maintainer chose to copy the weights file and the
  saved `R` to the laptop, each held to its SHA-256, to delete the machine, and to run the cases there with a new stage
  of the script, `tamper`, which prints the recorded program, the weights file's SHA-256 and the saved `R`'s size before
  the cases: the 56 cases were made in 22,146.8 s and all refused, natively and in the guest, each for its reason; the
  command, its honest proof first, took 23,559.6 s (6.5 hours, derived) at a peak of 15.73 GiB resident and a footprint
  of 13.34 GiB, with 6,435 MB swapped out while it ran (measured; the laptop's times are of another machine). A refused
  case shows that this change was refused, and nothing about changes that were not tried.
- **Its full request's memory**, counted by the census at a piece of 2^28 with nothing proved, against the
  benchmark's machine (one H200, at least 200 GiB of host memory and 500 GiB of disk, asserted): on the card
  235,639 MB at `R`'s opening, up to 256,324 MB with what the pool does not hold, 1.67 to 1.82 times 141 GB; on the
  host 342.8 to 413.0 GiB by `model/m32_plan.py`'s rule and 348.9 GiB measured with the witness in mapped files,
  about twice 180 GiB; the witness's files 327.8 GiB on the disk, 67 % of 500 GiB with the weights file and the saved
  `R`. The census's method held on Llama 3.2 1B: the same bytes as M32's census, phase for phase, and `nvidia-smi`
  read 8.8 % above it on the H200, carried to Llama 3.1 8B as the top of its range. Most of the peak is the request's
  columns (168,108 MB); one block of 32 holds 3.07 % of the request's cells; 67,531 MB at `R`'s opening do not depend
  on the number of blocks held.
- **The documents.** `research/runs/M31-llama3-8b.md`, `scripts/m31-llama3-8b.sh` and `scripts/m31-measure.py`,
  `model/m31_llama3_8b.py` with `tests/stage4/test_m31_llama3_8b.py` (in steps 1 and 9 of `scripts/test-all.sh`), the
  request files `tests/requests/llama3-8b-16x16.txt`, `-128x128.txt` and `-512x512.txt`; `SPEC-0005`'s sections 5.2,
  10 and 13; `docs/07-stage4-build-b.md`, section 15, "What M31 found"; item 4b of `plan/ROADMAP.md` and its table of
  milestones; `RESULTS.md`, `BUILDING.md`, `ADDING-A-MODEL.md`, `INTEGRATION.md`, `descriptions/README.md`. The
  README's table of models is unchanged. No security claim.

## 18 Dec 2026: RMSNorm's quotient held by form; GPT-2's width below 2^13

- **What was found.** `model/norm_ranges.py` (new) lists every relation of a row of both templates where an
  equation in the field stands for one in the integers, with its cells' ranges, its condition, the largest width
  that meets it and each model's width against it (derived). Two caps were above their relation's largest width:
  RMSNorm's quotient in Llama 3's form, below 2^52, exact to 4,095 against a cap of 4,096; and LayerNorm's in
  GPT-2's template, below 2^51, exact to 8,191 against a cap of 65,536. GPT-2 124M, Gemma 3 270M and Llama 3.2 1B
  are within both. At a width of 4,096, `crates/tensor/model-prove/tests/second_quotient.rs` built a row with the
  second quotient, `(ss + p) div n`, and the row's later cells made from it, and every relation and lookup of
  RMSNorm's row and of its element held, for sums of squares up to 2^32 - 2 (measured, on the code before the
  change).
- **What changed.** The quotient's top cell takes `bits - 48` bits, `bits` from the residual's bound
  (`kinds::rms::q2_bits`): 48 in Llama 3's form, 52 in Gemma 3's; four cells as before, the layout unchanged.
  GPT-2's template takes a width below 2^13. The witness, the card's relations and the host's build of the card
  follow. A tamper case of each form, "RMSNorm's second quotient", is refused by the lookup argument, natively and
  in the guest: 59 and 57 cases, 60 and 58 with milestone M37's case (the next entry). A refused case shows that
  this change was refused, and nothing about changes that were not tried. `norm_ranges.py --check` is in step 1 of
  `scripts/test-all.sh`.
- **What stays.** GPT-2 124M's statement, digest for digest. The guest's code changed: the program is recorded
  again with milestone M37's layout (the next entry). The program `v0.2.0` marks is of the code before the change.
  Gemma 3 270M is Google's model, released under the Gemma Terms of Use (https://ai.google.dev/gemma/terms); Llama
  3.2 1B and Llama 3.1 8B are Meta's models, released under Meta's Llama 3.2 and Llama 3.1 Community License
  Agreements; whoever runs `scripts/m10-setup.sh` or `scripts/m30-setup.sh` is bound by them.

## 18 Dec 2026: milestone M37, the request laid out block by block; the program recorded again

- **What changed.** The request's commitment is laid out a part at a time (`crates/tensor/model/src/layout.rs`, which
  `request_layout` calls): the embedding's part; one part a block of the model, from its first norm's rows; the
  head's, from its norm's rows; last, the exceptions and the five counts of the tables' rows. Within a part the
  segments go longest first, the stable sort of `Layout::new`; each part starts at a column boundary, a column of 2^24
  cells (in a request of fewer cells, of the power of two that holds them all); n is the height's bits and those of
  the columns. The guest
  derives the layout from the description and the proof's header, as before. `R`'s layout, every relation and the
  transcript's steps are as they were, and `crates/tensor/verify` is not changed, so the slice's and the block's
  programs are M15's and M17's.
- **Why.** A block's columns are now its own, whole columns: once a block is made, a prover can encode them and take
  them into the rows' hashes before the later blocks exist, and make the block again for the opening, with the same
  proof. The exceptions and the counts are known only at the end, and the exceptions' number is in the proof's
  header: last, they move no earlier column. Today's prover still holds every block.
- **The columns** (derived, `tensor model-sizes`): at 512 + 512 tokens 222 for GPT-2 124M (211 before), 353 for Gemma
  3 270M (335), 860 for Llama 3.2 1B (847) and 2,446 for Llama 3.1 8B (2,440), n unchanged (32, 33, 34, 36); at 16 +
  16 tokens 15, 23, 20 and 68 (4, 10, 17 and 56). The soundness notes' census, made again at this code, differs in
  the request's columns alone, and each term is the same (`research/soundness-terms-build-b.md`, section 12; derived).
- **A tamper case**, "wrong part", in each template: a proof made with block 0's first segment and the next part's
  first trading places, refused by the request's batching. With RMSNorm's second quotient (the entry before): 54, 60
  and 58 cases, natively and in the guest. A refused case shows that this change was refused, and nothing about
  changes that were not tried.
- **The program**, recorded again with both changes: 1,622,640 bytes, SHA-256 `c3bb3e47…2325`, key
  `0x00b544c0…941a`. The verifier of `main` refuses M34's proof, the asset of `v0.2.0`, as another program's
  (`REFUSED program`); at the tag, with the tag's script, it is VERIFIED and its nine changed cases refused (measured on
  the laptop, 18 Dec 2026). The README's command now clones the tag.
- **What was measured** (on the laptop, 0 GPU-hours). The exit test of the whole request with the new program
  passed (`research/runs/M37-general.md`): GPT-2 124M's full request of 512 + 512 tokens proved in 2,087.8 s, 104.0
  times the control (M33's run: 2,037.4 s, 94.2 times), with no swap-out, verified natively and in SP1's executor,
  the guest 241,548,165 PGU, 783,798 more than M33's run (+0.33 %), of it the request's opening +471,910 and the
  batching +309,451 (measured; the changes derived); its 54 tamper cases refused. Side by side
  (`research/runs/M37-layout.md`), M33's build, RMSNorm's quotient alone and M37's: at 16 + 16 tokens the layout
  added 1,152,673, 1,366,210 and 265,768 PGU to the guests of GPT-2 124M, Gemma 3 270M and Llama 3.2 1B (+0.98 %,
  +0.69 %, +0.17 %), where a column of the request's opening in M33's exit test, 53,502 PGU, projects 588,518,
  695,521 and 160,505 for the columns added (derived; projected). The projection priced only the opening; the
  batching's part grew too, the segments' offsets sharing fewer bits from one part to the next. GPT-2 124M's request
  of 16 + 16 tokens took 75.718 s where M33's build took 49.187 s (medians of three), its parts taking 15 columns
  where its cells filled 4. With M37's build 59 of Gemma 3 270M's tamper cases, all but the window's, which a
  request shorter than the window lacks, and Llama 3.2 1B's 58 were refused, natively and in the guest, the case of
  a column of the wrong part by the request's batching. A refused case shows that this change was refused, and
  nothing about changes that were not tried.
- **The documents.** `research/runs/M37-general.md` and `M37-layout.md`, `scripts/m37-layout.sh`,
  `model/m37_layout.py` with `tests/stage4/test_m37_layout.py` (in steps 1 and 9 of `scripts/test-all.sh`);
  `docs/07-stage4-build-b.md`, sections 1 and 18; `RESULTS.md`, `CHANGELOG.md`, `README.md`, `INTEGRATION.md`,
  `BUILDING.md`, `plan/ROADMAP.md`, `programs/README.md`, `crates/README.md`, `CLAUDE.md`; the two soundness notes'
  figures, computed again (no new claim: the bound of D-026 is stated for M33's program). Gemma 3 270M is Google's
  model, released under the Gemma Terms of Use (https://ai.google.dev/gemma/terms); Llama 3.2 1B and Llama 3.1 8B are
  Meta's models, released under Meta's Llama 3.2 and Llama 3.1 Community License Agreements; whoever runs
  `scripts/m10-setup.sh` or `scripts/m30-setup.sh` is bound by them. No security claim.

## 18 Dec 2026: milestone M38, first part: the card's memory by form

- **What changed.** The card's engine (`crates/tensor-card`) can hold a request's proof in less memory, with the same
  proof word for word (`Memory::All`; nothing switches it on yet, and no card has run it). Every cell of the request
  is held at its class by form, a byte, two, four or a whole word, by its kind and column
  (`crates/tensor/model-prove/src/widths.rs`); a value outside its class is a problem of the witness, reported with
  its segment, its domain's kind and its column, never cut short. `R` is held as the weights file's int8 entries and a side table of the header's words and the
  int32 entries. The products' operands are bound on the card; the batching runs in two passes over claim tables; the
  request's columns are made again from the cells where the batching and the openings read them, and are never held
  whole; `R`'s queried rows are int8 products on the card (`__dp4a`, declared in the laptop's stand-in header too);
  the counts of the tables' rows stay on the card through the witness. Every new buffer is one of the engine's
  `Buf`s, which `bufs_peak` counts. The guest program is M37's, unchanged, and so are `R` and every proof's bytes.
- **Why.** The memory a request's proof takes on one card bounds the largest model a card proves alone; M32 found the
  engine's peak of Llama 3.2 1B's full request at 81,151 MB on an H200 (measured, `research/runs/M32-h200.md`).
- **What was held** (on the laptop, the host's build of the card's passes, 0 GPU-hours). Every test of
  `crates/tensor-card`, among them `tests/engine.rs`'s proofs of the synthetic models of the three templates and of
  GPT-2 124M's request of 16 + 16 tokens at a piece of 2^22 with the new way beside M36's, each equal word for word
  to the CPU prover's, at holds of 26 and 2 on the synthetic models; `tests/classes.rs` (a class's values packed as
  they are, a value outside its class refused with its kind and column, the products' operands bound on the table
  equal to the CPU's, `R`'s copy and side table the weights file's bytes) and `tests/rows.rs` (`R`'s rows by int8
  products equal to the encoded columns' symbols, its combined column from the copy).
- **What was counted** (`research/runs/M38-census.md`, `scripts/m38-census.sh`, `model/m38_census.py`). `tensor
  model-memory-form` counts the engine's buffers phase by phase from a description and the request's size alone. On
  GPT-2 124M's request of 16 + 16 tokens, the trees and the witness the card's table's, its peak is 1.00002 of the
  engine's own count, 3,694,232,168 bytes (the margin of 5 % stated before the count was measured; derived beside
  measured), and the new way holds 0.592 of M36's at once (measured). At 512 + 512 tokens and a piece of 2^28, every
  block held, the engine's peak is 26.4 GB for GPT-2 124M, 29.4 GB for Gemma 3 270M, 47.6 GB for Llama 3.2 1B and
  110.6 GB for Llama 3.1 8B, the lookup arguments the largest phase but in Gemma 3 270M's; a cell takes 2.05 to 2.12
  bytes (derived). With the process's own memory on the card, 9.1 GB, and SP1's server beside it, 28.6 GB (derived
  from M32's and M36's samples, each at the largest the records give), the first three are under a line of 132.1 GB;
  Llama 3.1 8B's is 148.2 GB, above 140,000 MiB, and 119.6 GB without SP1's server beside; with it beside, 24 of 32
  blocks held would bring it under the line (projected: holding fewer blocks is the second part's).
- **Not known.** The new code's time and its memory on a card: the card's build was checked by clang's syntax check
  only. SP1's server's memory beside a guest larger than GPT-2 124M's. The census leaves out what the card's table
  makes itself and the buffers of the table's witness.
- **The documents.** `research/runs/M38-census.md`, `scripts/m38-census.sh`, `model/m38_census.py` with
  `tests/stage4/test_m38_census.py` (in steps 1 and 9 of `scripts/test-all.sh`); `docs/07-stage4-build-b.md`,
  section 19; `CHANGELOG.md`, `BUILDING.md`, `crates/README.md`, `CLAUDE.md`. Gemma 3 270M is Google's model,
  released under the Gemma Terms of Use (https://ai.google.dev/gemma/terms); Llama 3.2 1B and Llama 3.1 8B are Meta's
  models, released under Meta's Llama 3.2 and Llama 3.1 Community License Agreements; whoever runs
  `scripts/m10-setup.sh` or `scripts/m30-setup.sh` is bound by them. No security claim.

## 18 Dec 2026: milestone M38, second part: N blocks held, and the switch

- **What changed.** The card's engine (`crates/tensor-card`) can hold N of GPT-2's blocks at once and make each other
  block again where a pass reads it (`Memory::Blocks`), with the same proof word for word. A block that goes keeps on
  the card its weights and the stream before it, and its segments and products' outputs that another part reads; it
  is counted for the witness as it is first made, then made again by the card's maker of blocks (`Blocks::again`)
  where the domains' inputs are laid out, the boxes' values read, the products' operands bound, and the columns made
  for the commitment, the batching and the openings. The setting needs GPT-2's template and the witness made by the
  card's table, and refuses the rest. The switch `CARD_MEMORY=off|all|N` (`crates/tensor-host/src/card.rs`, off by
  default) turns the memory of M38 on for `tensor card-prove` and `tensor card-session`; the line `card_memory` gives
  each block's makings, `card_bufs` the engine's high mark under each pass, and each request of a session the start
  and end of its tensor and SP1 proofs on the machine's clock. The guest program is M37's, unchanged, and so are `R`
  and every proof's bytes.
- **Why.** Holding fewer blocks lowers the card's peak where the request's cells are most of it: at 512 + 512 tokens
  the census gives GPT-2 124M's engine 21.4 GB with 2 blocks held against 26.4 GB with every block (derived), and
  Llama 3.1 8B with SP1's server beside, 148.2 GB with every block held and above an H200's 140,000 MiB, would need
  fewer blocks held (projected).
- **What was held** (on the laptop, the host's build of the card's passes, 0 GPU-hours). `crates/tensor-card`'s
  tests: the proofs of the synthetic GPT-2 models and of GPT-2 124M's request of 16 + 16 tokens at a piece of 2^22,
  with 2 blocks held and with 1, each equal word for word to the CPU prover's, each block that stays made once and none
  made again for the witness's count; every block made again equal to the CPU's, cell for cell (`tests/witness.rs`);
  the batching from the claims' tables equal to the CPU's on random columns at four holds (`tests/batching.rs`); the
  setting refused for the rotated template and for a witness the card's table did not make. A session of one request
  of a synthetic model at `all` and at 2 blocks with SP1's CPU prover: the tensor proofs and claims `card-prove`'s
  with the switch off, both SP1 proofs accepted by `card-sp1-verify` (`crates/tensor-host/tests/session.rs`).
- **What was counted.** The census at N (`tensor model-memory-form`) now counts what the engine holds as built: the blocks
  before the N-th, the segments and outputs read across parts, one slot, a block made again, and each going block's
  weights and stream (`research/runs/M38-census.md`, run again with a fourth section). On GPT-2 124M's request of
  16 + 16 tokens with 2 blocks held its peak is 1.00706 of the engine's own count, 3,663,892,968 bytes, inside the
  margin of 5 % stated before the count was measured; the engine made the 11 blocks that go again 87 times in all
  (measured). At 512 + 512 tokens and a piece of 2^28 the engine's peak with 2 of GPT-2 124M's blocks held is 21.4 GB
  (derived), where the first part's census gave 22.9 GB, counting each block that goes at its whole size. Llama 3.1
  8B with SP1's server beside comes under the line of 132.1 GB with 25 of its 32 blocks held, 130.2 GB, where the
  first part's census gave 24 blocks and 129.9 GB, and under 140,000 MiB with 31, 145.7 GB (projected: the card makes
  GPT-2's blocks again only).
- **Not known.** The setting's time and memory on a card; how often a block is made again at 512 + 512 tokens (on the
  laptop, 6 to 8 times a block in every test). The run on a rented H200 (`scripts/m38-gpu.sh`, packed by
  `scripts/m38-bundle.sh`) waits for the maintainer's decision: 0.78 GPU-hours (0.64 to 1.09), 0.50 if it stops at the card's check GPU-hours, projected
  (`python3 -I model/m38_plan.py`).
- **The documents.** `research/runs/M38-census.md` (run again, with a fourth section), `scripts/m38-census.sh`,
  `model/m38_census.py` with `tests/stage4/test_m38_census.py`; `scripts/m38-gpu.sh`, `scripts/m38-bundle.sh`,
  `tests/m20/test_m38.py`, `model/m38_plan.py` (in step 1 of `scripts/test-all.sh`); `docs/07-stage4-build-b.md`,
  section 20; `CHANGELOG.md`, `BUILDING.md`, `crates/README.md`, `CLAUDE.md`. Llama 3.1 8B is Meta's model, released
  under Meta's Llama 3.1 Community License Agreement; whoever runs `scripts/m30-setup.sh` is bound by it. No security
  claim.

## 18 Dec 2026: milestone M38 on one H200: the memory of M38 on a card

- **What ran** (`research/runs/M38-h200.md`, `scripts/m38-gpu.sh`, `model/m38_h200.py`). Two rented H200s, one after
  the other, each deleted as soon as its run ended; the project's instances and disks were counted 0 before and after
  each. The first, of commit `ea7fdb7`, ran the card's check: every file of `crates/tensor-card`'s tests under the
  feature `cuda` exited 0, 23 tests passed, in 1,266 s, among them GPT-2 124M's request of 16 + 16 tokens at every
  way, 2 blocks and 1 among them, word for word against the CPU prover. The run then stopped: `ran` in
  `scripts/m38-gpu.sh` looked for `test NAME ... ok`, and cargo prints a test that must panic as
  `test NAME - should panic ... ok`; `tests/m20/test_m38.py` had held each named test to its file, not to the line
  cargo prints for it.
  Mended in commit `e25fc1d`: `ran` takes either line, and a test gives the script's own `ran` the lines cargo prints
  for every test the run names, made from each test's attributes. The second machine ran the whole run.
- **What was found.** M35's five requests of 512 + 512 tokens took 53.712 s a reply with M36's switches, 58.676 s with
  every value held at its class by form (`CARD_MEMORY=all`) and 61.753 s with 2 of GPT-2 124M's 12 blocks held
  (`CARD_MEMORY=2`), 1.092 and 1.150 times as long; the engine's peak on the card was 36,884 MB, 26,368 MB and
  19,795 MB, 0.715 and 0.537 of the first (measured; ratios derived; one session each way). Every tensor proof of the
  second and third sessions was the first's, byte for byte; the six proofs of 16 + 16 tokens, three with M36's
  switches and three with every block held, were the CPU prover's proof of that request in M37's record; request 0's
  SP1 proof of the first session VERIFIED on the laptop. The census was the engine's peak with every block held (1.000
  of it) and above it with 2 blocks held (1.081). SP1's server's own memory on the card, sampled for the first time:
  27.5 to 28.1 GB at its highest in each of the 15 SP1 proofs; the census had taken 28.6 GB. With 2 blocks held each
  request made its blocks again 87 times, the counts of 16 + 16 tokens. The card's check took 1,258 s on the second
  machine.
- **GPU-hours**: 0.469 and 0.718, 1.188 in all (derived), each machine within the cap of 1.5; `model/m38_plan.py` had
  projected 0.78 (0.64 to 1.09) for one whole run.
- **Not known.** A spread of the sessions (one each way); any other model's request with the settings on a card;
  serving on the machine, so no multiple is given.
- **The documents.** `research/runs/M38-h200.md`, `model/m38_h200.py` with `tests/stage4/test_m38_h200.py` (both in
  `scripts/test-all.sh`); `docs/07-stage4-build-b.md`, section 20; `RESULTS.md`, `plan/ROADMAP.md`, `INTEGRATION.md`,
  `CHANGELOG.md`, `BUILDING.md`, `crates/README.md`, `CLAUDE.md`. No security claim.

## 19 Dec 2026: milestone M39, the witness of Llama 3's form on the card

- **What changed.** The card's table (`crates/tensor-card`) makes the witness of Llama 3's form of the rotated
  template, a block at a time, as it makes GPT-2's since M36: one pass for each operation of the library in that form
  (`include/card/lwitness.cuh`), called block by block by `LBlocks` (`src/lwitness.rs`), the cells and the products'
  outputs left on the card where the proof reads them. Its products are int8 products: each operand is cut into
  pieces of 7 bits, the top piece signed; each pair of pieces is one product with 32-bit sums (cuBLAS's `cublasGemmEx`
  on a card, a loop on the host), and the pieces' sums are added with their shifts in 64 bits. The engine's maker of
  blocks is generic (`Maker`), so the setting N of M38 makes Llama's blocks again from their int8 weights and the
  stream before them; `CARD_MEMORY=N` takes Llama 3's form with `CARD_WITNESS=card`. `crates/tensor/model-prove` asks
  the engine for the rotated template's witness first (`Counter::rparts`), and the CPU prover's counter answers
  nothing. Gemma 3's form is not asked of the table and keeps the CPUs' witness. The table refuses a model whose heads
  or key heads are not powers of two, and a block with a value outside its cells or its pieces: the CPUs then make the
  witness, and `card_witness_by` gives the reason.
  The guest program is M37's, unchanged, and so are `R` and every proof's bytes.
- **Why.** M38's setting N held GPT-2's blocks only, so Llama 3.1 8B's settings of fewer blocks were projected; and the
  witness was the largest part of Llama 3.2 1B's full request left to the CPUs: 75.432 s of the command's 171.12 s on
  an H200 (measured, M32, M30's program).
- **The bound.** `model/m39_int8.py` reads the statement's bounds from `crates/tensor/full/src/block.rs` and the pieces
  of each product from `lwitness.cuh`, and derives that no sum reaches 2^31 at any size the statement takes, Llama 3.2
  1B's and Llama 3.1 8B's among them: the sum of a pair of pieces at most 0.124 of 2^31, a product's whole sum at most
  0.9999 of it, at the bound that the statement's width of the activations sets (derived;
  `tests/stage4/test_m39_int8.py` holds it to the constants).
- **What was held** (on the laptop, the host's build of the card's passes, 0 GPU-hours; `research/runs/M39-laptop.md`).
  The int8 products against plain integer products on every product shape of Llama 3.2 1B and Llama 3.1 8B, at their
  operands' extremes and at random (`tests/gemm.rs`); the table's witness against the CPUs', cell for cell, by value and
  by form, on the three synthetic models of Llama 3's form and on Llama 3.2 1B's request of 16 + 16 tokens (8,191
  segments and 181 products' outputs), every block made again (`tests/witness.rs`); every proof the CPU prover's, word
  for word: the synthetic models in every way of the engine, and Llama 3.2 1B's request of 16 + 16 tokens at a piece of
  2^22 with the card's witness at `off`, at `all` and with 2 blocks held (`tests/engine.rs`; five proofs in 2,385 s,
  measured); the refusals: a wrong reply, by the table and then by the CPUs, and the setting N without the table's
  witness.
- **What was counted.** With 2 of Llama 3.2 1B's 16 blocks held on that request, 117 makings again (measured); the
  engine's own count of its buffers 5,303,801,008 B with every block held and 5,702,023,872 B with 2 (measured, the
  host's build), and the census 1.00002 and 1.0164 of it (derived). At 512 + 512 tokens and a piece of 2^28 (derived; a
  card's peak projected), Llama 3.1 8B with SP1's server beside comes under a line a tenth below an H200's 140,000 MiB
  (assumed) with 18 of its 32 blocks held and under the 140,000 MiB with 22, where M38's census, with the CPUs' witness,
  gave 25 and 31: the card's witness keeps its products' outputs on the card until the first batching, 13.2 GB with
  every block held (`model/m39_census.py`).
- **Not known.** Everything of a card: cuBLAS's int8 products, NVIDIA's compiler on `card.cu` with cuBLAS (clang's
  syntax check passed for sm_89 and sm_90), the witness's time and memory, Llama 3.2 1B's request of 512 + 512 tokens
  cell for cell. The run on a rented H200 (`scripts/m39-gpu.sh`, packed by `scripts/m39-bundle.sh`, rehearsed by
  `tests/m20/test_m39.py`) waits for the maintainer's decision: 0.93 GPU-hours (0.70 to 1.50), 0.66 if it stops at
  the card's check, projected (`python3 -I model/m39_plan.py`).
- **The documents.** `research/runs/M39-laptop.md`, `scripts/m39-laptop.sh`; `model/m39_int8.py` with
  `tests/stage4/test_m39_int8.py`; `model/m39_census.py` with `tests/stage4/test_m39_census.py`; `crates/tensor-card`'s
  `tests/gemm.rs`; `scripts/m39-gpu.sh`, `scripts/m39-bundle.sh`, `tests/m20/test_m39.py`, `model/m39_plan.py` (in step
  1 of `scripts/test-all.sh`); `docs/07-stage4-build-b.md`, section 21; `CHANGELOG.md`, `BUILDING.md`,
  `INTEGRATION.md` (the switches' rows), `crates/README.md`, `CLAUDE.md`. Llama 3.2 1B and Llama 3.1 8B are Meta's
  models, released under Meta's Llama 3.2 and Llama 3.1 Community License Agreements; whoever runs
  `scripts/m30-setup.sh` is bound by them. No security claim.

## 19 Dec 2026: milestone M40: the session's order, on the laptop

- **What changed.** `tensor card-session` takes `CARD_SP1=beside|after` (`crates/tensor-host/src/card.rs`). `beside`,
  the default, is milestone M35's order: SP1's client, which starts SP1's GPU server, and the key before the first
  request, then each request's tensor proof and SP1 proof in turn. `after` makes every request's tensor proof first and
  keeps each in the process's memory; then it gives the card back (`cardd_card_memory` in
  `crates/tensor-card/cuda/card.cu`, under `ONE_CALLER`: the encoders' tables and the scratch buffers freed, then the
  pool trimmed to nothing with `cudaMemPoolTrimTo`, after a synchronize, as NVIDIA's documentation counts an
  allocation freed asynchronously and not yet observed by the host as outstanding: CUDA Runtime API 13.5,
  https://docs.nvidia.com/cuda/cuda-runtime-api/group__CUDART__MEMORY__POOLS.html , read 19 Dec 2026) and drops `R`'s
  values and tree; and only then starts SP1's client, sets up the key and makes the SP1 proofs in order, each
  request's line `card_session_request` after its SP1 proof, as the adapter reads them. The line
  `card_session_before_sp1` gives the card's memory just before SP1's client starts, in either order. An unknown order
  or prover is refused before anything is read or written; before M40 an unknown prover was refused after the set-up,
  with the session's folder made.
- **The weights in a session.** Read or mapped once a session, already. Hashed for `R`'s saved tree, where there is
  one, and again for each request's commitment: since M40 once, in the set-up (`hash_s` on `card_session_setup`).
  Nothing is page-locked anywhere in the tree. `R`'s int8 copy on the card (M38) is made once an engine, so once a
  request, from values held on the host; M40 does not change it.
- **The replies on the card: not built.** The adapter writes the replies with `tensor model-request`, one CPU core a
  reply, five at once, between its marks `generation.start` and `generation.end`: M35's five took 17.705 s (measured,
  `research/runs/M35-h200.md`), and one reply of Llama 3.1 8B of 512 + 512 tokens took 552.115 s on one core of M31's
  machine (measured, `research/runs/M31-llama3-8b.md`). The benchmark takes generation out of the proving part, and
  ranks by the proving multiple (`STANDARD.md` at commit `b1522422`, sections 4.2 and 4.3). Making the replies on the
  card needs Llama's integer forward pass on the card, a cache of keys and values and a greedy loop, held to
  `crates/llama3`'s replies, and a change to the adapter: not small, so not in M40.
- **The census by order** (derived, `scripts/m40-census.sh`, `model/m40_session.py`). The engine's peak is the same in
  either order, and the same as M38's census; beside SP1's server the engine holds it at `beside` and nothing at
  `after`. With the process's own memory and SP1's server from M38's census, Llama 3.1 8B's request of 512 + 512 tokens
  holds 119.6 GB of the card at `after`, 0.815 of the limit of 146.8 GB and under the line a tenth below it, 132.1 GB
  (both assumed, M38's census), whatever the process keeps once it has given the card back; at `beside`, 148.2 GB,
  above both: M38's census's figures without and with SP1's server beside the engine. For GPT-2 124M, whose engine
  holds less than SP1's server, `after` holds 35.4 to 37.7 GB, by what the process keeps.
- **The tests.** `crates/tensor-host/tests/session.rs`: two requests of a synthetic model in a session at each order,
  with M38's memory and SP1's CPU prover, gave the same tensor proofs and claims, `card-prove`'s, and SP1 proofs with
  the same public values, each verified; the lines in each order's order; an unknown order or prover refused before
  anything is read or written. `crates/tensor-host/tests/order.rs`: the census's line `form_order` in each order.
  `tests/m20/test_m40.py`: the card's step, `scripts/m40-session.sh`, rehearsed with stand-ins whose lines are
  rendered from `card.rs`'s format strings, stopped for each of six reasons; `scripts/m40-peaks.py` on made-up samples.
- **Not known.** What the process keeps on the card once it has given the card back; SP1's server's memory when it
  starts after the tensor proofs; both orders' proofs and times on a card. Two sessions of GPT-2 124M on one H200 are
  projected at 0.180 GPU-hours (0.160 to 0.254), `model/m40_session.py`.
- **The documents.** `research/runs/M40-session.md`, `model/m40_session.py` with `tests/stage4/test_m40_session.py`
  (both in `scripts/test-all.sh`), `tests/m20/test_m40.py` (in `scripts/m20-local.sh`); `CHANGELOG.md`,
  `crates/README.md`, `CLAUDE.md`, `research/evidence/sp1-findings.md` (H26). No security claim.

## 19 Dec 2026: CI in parallel jobs, its long shards skipped when their inputs passed before

- **Why.** In the run of the pull request of M40 (#65), on 19 Dec 2026, the one job `cpu` took 2,875 s, its steps one
  after another, of which `crates/tensor`'s `cargo test` 887 s and `crates/tensor-card`'s, part 1 of
  `scripts/m20-local.sh`, 1,417 s (measured: the step times and the log's timestamps of GitHub's run 50409791897). In
  that run `tests/engine.rs` of `crates/tensor-card` took 1,237 s, and of `crates/tensor`, `tests/llama3.rs` 215 s,
  `tests/checks.rs` 138 s, `tests/gemma3.rs` 110 s and `tests/model.rs` 81 s (measured, the log's lines `test
  result`). A change of documents or scripts waited for all of it, though neither crate reads a document, a Python
  file or a script.
- **The jobs.** `.github/workflows/cpu-tests.yml` runs its steps as jobs at once, each on its own machine; none needs
  another's output, and the job `cpu`, which merges read, needs them all and passes only if every one passed (`if:
  !cancelled()`, so a failed job still gets its verdict). `checks`: steps 1 and 7, and the rules below. `rust`: steps 2
  and 6. `python`: step 5 and step 9's tests of the scripts. `verifiers`: step 9's three verifiers. `gpu-kits`:
  `scripts/m16-local.sh` and `scripts/m20-local.sh --no-cargo`. `tensor`, three shards: `tensor-model-prove`'s
  `tests/llama3.rs`; its `tests/gemma3.rs` and `tests/model.rs`; the rest of it and every other package. `card`, four
  shards: the three tests of `tests/engine.rs` on the synthetic models of each template, each alone by its exact name,
  and every other test, which skips those three by name. Listed with `cargo test -- --list` on the laptop, the shards
  hold the whole command's 99 tests of `crates/tensor` and 39 of `crates/tensor-card`, each once. A new push to a pull
  request cancels its run in progress; a run on `main` is never cancelled. What each test checks is unchanged.
- **The markers.** Each shard of `tensor` and `card` has a key over its inputs: the SHA-256 of `rustc -V`, `cargo -V`
  and the C++ compiler's version (the build script of `crates/tensor-card` compiles `ffi/host.cpp` with it), and of
  the lines of `git ls-tree -r HEAD` for every tracked file but `*.md`, `*.py` and `scripts/`, under the shard's name
  and the word `v1`, which changes with the scheme. When the shard passes, a marker is saved in the Actions cache under
  its key; nothing is saved after a failure, nor when a tracked file differs from HEAD after the tests. A run whose key
  has a marker skips that shard's tests. A pull request's run reads the markers saved by its own runs and by runs on
  `main`, and no other pull request's; a run on `main` reads only `main`'s (GitHub's documentation, "Dependency
  caching", "Restrictions for accessing a cache",
  https://docs.github.com/en/actions/reference/workflows-and-actions/dependency-caching , read 19 Dec 2026). Each
  shard's summary says whether it ran or was skipped, with its key. Running the workflow by hand runs every shard.
- **What holds them.** The job `checks` fails when a `.rs` file of `crates/tensor`, `crates/tensor-card`,
  `crates/model`, `crates/gemma3`, `crates/llama3` or `crates/claim` holds a string ending `.md"` or `.py"`, a path
  through `scripts/`, or starts a program, or when a manifest of theirs reaches by path a crate outside that list. On
  19 Dec 2026 their tests read only `tests/fixtures/`, `tests/vectors/`, `tests/requests/`, `descriptions/` by their
  `.txt` names, and `out/` where a weights file is (CI makes none). It also fails when a test file of
  `tensor-model-prove` is in no shard of `tensor` or in two, when the shard `rest` of `card` does not skip exactly the
  tests the others run alone, or when such a test's name is not unique in the crate; a shard that runs one test alone
  fails if that test did not run.
- **`scripts/m20-local.sh`** takes `--cargo` (part 1) or `--no-cargo` (parts 2 to 4); with no argument it runs the
  four as before, with the same lines, as `scripts/test-all.sh` and `scripts/m20-bundle.sh` run it.

## 19 Dec 2026: milestone M41, the batching's claims' tables a column at a time

- **What was slow.** Under the memory of M38 (`CARD_MEMORY=all` or N) the batching makes the claims' tables in a first
  pass: on one H200 that step, the host's lap "batching: the claims' tables", took 8.116 s of GPT-2 124M's request of
  16 + 16 tokens (median of three) and 11.903 s of each of its requests of 512 + 512 tokens (mean of five), where the
  whole batching took 1.403 s and 3.105 s with the setting off (`research/runs/M38-h200.md`, measured). On the
  laptop's host build of the card's passes the same step took 0.375 s and 6.267 s (measured): the cost was the card's.
- **The cause.** The step called the card's table three times a claim (`eq_table`, `fold_high`, `add_eq`). `fold_high`
  (`crates/tensor-card/cuda/card.cu`) summed a claim's segment in about 2^20 threads, then added each of the 2^J
  sums' partial sums in one thread: min(2^(20 - J), 2^(log - J)) values one after another for a segment of 2^log
  entries, one for a block of shorter ones. At GPT-2 124M's request of 512 + 512 tokens J is 6 and at `R` 1: 64
  threads of up to 16,384 values, and 2 of up to 524,288. Over the claims those values (S) are 109.86 million at 512 +
  512 tokens and 75.92 million at 16 + 16 (`model/m41_batching.py`, from the bench's counts, derived); M38's step over
  S is 108.3 ns and 106.9 ns, within 1.3 %, while the columns made again are 230 and 23: the step was those serial sums.
  J grows with the request's size (n - 26): Llama 3.2 1B's request of 512 + 512 tokens has J of 8 (5 at `R`) and S of
  27.11 million, Llama 3.1 8B's J of 10 (7) and S of 21.02 million: on the card the old step did not grow with the
  columns, and was largest at GPT-2 124M.
- **What changed.** The step calls the table once a claimed column, `claim_tables` (`crates/tensor-card/
  include/card/batching.cuh`, both builds, under `ONE_CALLER`): each unit (a claim on 2^J entries or more, or a block of
  2^J entries for the shorter ones) gets two tables of eq over its high coordinates, of 2^(k/2) and 2^(k - k/2)
  entries, made on the card; its sums are cut into tiles of at most 2^max(16, J + 8) entries, a block of 256 threads a
  tile, the tile's values of eq in shared memory and its lanes added there; then a thread a sum adds a unit's tiles, and
  a thread a sum makes its weights. The engine (`ColumnUnits`, `crates/tensor-card/src/engine.rs`) writes a column's
  units, claims, coordinates and tiles as words into one buffer. The column is made again once, as before; `fold_high`
  stays in the table, uncalled. The census of `tensor model-memory-form` counts the new buffers (`column_form`).
- **Same bytes.** The sums are of the same field elements, in another order. `crates/tensor-card/tests/batching.rs`
  holds the engine's batching to `commit::batch`'s, point and words, on random columns at three or four holds, and on
  segments of 2^17 and 2^18 entries at J of 1, 2, 6, 9, 10 and 18 (units of several tiles, tables of more than 256
  entries); `tests/engine.rs` holds every proof to the CPU prover's at off, every block held, 2 blocks and 1, on the
  synthetic models and on GPT-2 124M's request of 16 + 16 tokens (host's build; `research/runs/M41-laptop.md`).
- **The laptop's times** (measured; a new bench, `tensor card-batching`, the engine's batching of a request's layout
  on synthetic values): the step 2.4 and 3.7 times faster at GPT-2 124M's 16 + 16 tokens (the request and `R`), 1.9 and
  3.7 times at 512 + 512, 2.1 and 2.6 times at Llama 3.2 1B's, 2.3 and 1.8 times at Llama 3.1 8B's; the whole batching
  1.06 to 1.23 times, its second pass being most of it there. The engine's own count of its buffers in the batching and
  the census of Llama 3.1 8B's request are the same before and after.
- **On an H200** (projected, `model/m41_batching.py`; the model step = c S + m C + u E before and m C + a C + u E
  after, a of 60 us a column assumed, u M16's measured time of an element combined or fitted). GPT-2 124M at 512 + 512
  tokens: the step 0.19 to 0.20 s, the whole batching 0.49 to 0.50 s with every block held and 1.11 to 1.12 s with 2
  blocks, against off's 3.10 s, measured by M38: the goal met, projected. Llama 3.2 1B: 3.7 to 3.8 s before, 0.8 to
  1.0 s after; Llama 3.1 8B: 4.7 to 5.1 s before, 2.6 to 3.1 s after, what remains being the columns made again or the
  entries read, which M38's two points cannot tell apart. The card's check for a rental, `scripts/m41-card.sh`
  (function `m41_card_check`: GPT-2 124M's sessions of five requests at off and all, the batching a request in each and
  the same proofs), 0.140 GPU-hours on one H200 (projected). No card has run the new kernels.
- Llama 3.2 1B and Llama 3.1 8B are Meta's models, released under Meta's Llama 3.2 and Llama 3.1 Community License
  Agreements; whoever runs `scripts/m30-setup.sh` is bound by them. Only their descriptions were read. No security
  claim.

## 20 Dec 2026: milestone M43, R's copy once a session and SP1 beside the next tensor proof, on the laptop

- **What was slow.** In milestone M42's session of Llama 3.1 8B on one H200 (five requests of 512 + 512 tokens,
  `CARD_SP1=after`, every block held), each request's tensor proof took 196.2 to 197.5 s, and its lap "witness: inputs
  to the card" 45.1 to 46.1 s of it (measured): `R`'s copy on the card, made again for every request. M38's way made
  each of `R`'s values as an 8-byte word on the host, sent the 8 bytes and packed them to one on the card, piece by
  piece: at 8B about 8.0 x 10^9 int8 entries, 64 GB made and sent to keep 8 GB, 5.69 ns an entry on the H200
  (`model/m43_plan.py`, derived). SP1's proof of each request then took 90.2 to 94.3 s, the card alone with it; the card
  was busy 68.9 to 70.2 % of a tensor proof and 43.6 to 54.5 % of an SP1 proof (derived from M42's samples).
- **What changed.** (A) Under the memory by form the engine keeps `R`'s copy and its cells after `R`'s opening
  (`keep_r`) and is given the one made before (`give_r`), used if it is of the same layout and classes, else made
  again; the session hands it from request to request and gives it back with the card under `after`. The copy is now
  packed on the host's threads straight from the mapped file (`pack_i8`, `Reader::seg_part`) and sent as bytes. (B)
  `CARD_SP1=overlap`: SP1's client and key first, then request k's SP1 proof on a thread of its own while this thread
  makes request k + 1's tensor proof, one SP1 proof at a time; a request's line follows its SP1 proof, its `seconds` the
  time since the line before, so that the set-up and the requests sum to the session. The lines `card_session_request`
  and `card_session` are M40's; `card_r_copy` is new. `card-session` takes the prover `mock` for tests (the guest in
  SP1's executor, its public values checked, no SP1 file). The census reads `overlap` as `beside` and prints
  `form_session`. No verifier, no guest and no proof changed.
- **The laptop's figures** (`research/runs/M43-h200.md`). Llama 3.2 1B's copy of `R` on the host's build of the
  table: 3.892 s M38's way, 1.354 s M43's (packed 1.209 s on 14 threads, sent 0.063 s), the same bytes (measured).
  The census by form: a session holds 8.04 GB between two requests at Llama 3.1 8B (the copy and its side table), and
  at every setting counted its peak is the request's (derived). With SP1's server beside it (26,626 MiB, M42's highest
  sample), 22 of Llama 3.1 8B's 32 blocks held fit under the line of 132.1 GB, 21 with the tensor process's own memory
  counted too (derived): at 21, 12 blocks go, about 95 makings a request, 4.9 s (2.6 to 12.3) a tensor proof
  (projected). SP1's guest in its executor on M42's proof of 512 + 512 tokens: 455,022,508 cycles, 572,931,955 gas, of
  which the opening of the request 24.9 % (124,236 SHA-256 blocks: its rows, 2,446 columns wide, hashed at the leaves),
  the zero-checks 22.0 %, the lookup arguments 21.6 %, the batching 13.0 %; on its proof of 16 + 16 tokens 389,587,471
  gas, the opening 4.2 % (measured). SP1's step on the H200 through those two points: 0.131 s a million gas and 17.7 s
  a proof (derived).
- **Projected on one H200** (`model/m43_plan.py`, with the set-up marked as once a session): a reply of Llama 3.1 8B
  245.9 s with A (5,704 times the benchmark's serving time, asserted), 176.5 to 213.0 s with A and B at 21 blocks held
  (4,093 to 4,940 times), against M42's 289.9 s (6,725 times, measured and derived); GPT-2 124M's 31.4 to 40.1 s with A
  and B against M42's 44.3 s under `beside`. The low end has the card's busy time of the two proofs shared with no loss,
  the high end each one's added whole to the other's: without MPS two processes take the card by turns.
- **One SP1 proof for a session's five replies** (read from the benchmark's `STANDARD.md`, not built): its figure 14
  divides a proof's bytes by the requests it covers, but its integrity criterion asks for a bound of one reply or of
  each member of the batch, and its proving batch is the workload's batch size, 1 for Llama 3.1 8B: not clearly
  accepted. It would be another guest program and key.
- **Tests** (the laptop, host's build): `crates/tensor-card/tests/rcopy.rs` (5 tests, and one ignored timing);
  `crates/tensor-host/tests/session.rs`'s `the_orders_and_settings_give_the_same_bytes` (each order at off, all and 2,
  two requests, the prover `mock`) and `tests/order.rs`, run with `--features card-host`; `scripts/m20-local.sh`
  passed (1,424 s) and `scripts/test-all.sh --quick` passed (2,310 s). Llama 3.2 1B and Llama 3.1
  8B are Meta's models, released under Meta's Llama 3.2 and Llama 3.1 Community License Agreements; whoever runs
  `scripts/m30-setup.sh` is bound by them. No security claim.

## 20 Dec 2026: milestone M43, the run's script for one H200

- **The run** (`scripts/m43-gpu.sh`, its functions `scripts/m43-session.sh`, its bundle `scripts/m43-bundle.sh`; the
  plan in `research/runs/M43-h200.md`, section 5): GPT-2 124M's session of M35's five requests of 512 + 512 tokens,
  every block held, then Llama 3.1 8B's of M42's five at the setting 21, both with A and B; where Llama 3.1 8B's fails
  by itself and no proof differed, its session with A alone (every block held, `CARD_SP1=after`) follows. The machine
  downloads the two models' integer weights files and the trees of their `R` beside the build, from the maintainer's
  own storage at addresses written on the machine for the run, each held to its SHA-256 in the bundle; each tensor
  proof and claim is held to those of M42's run as soon as the session prints it, and one that differs ends the
  session at once. The four windows of M42's requests (`tests/requests/llama3-8b-512x512-w128.txt` to `-w512.txt`,
  M42's files byte for byte) come with it.
- **Its time** (`model/m43_plan.py`, section 5, from M42's rental, measured, and the sessions, projected): 29.9 to 33.7
  minutes billed, 0.50 to 0.56 GPU-hours (0.48 to 0.60 over the assumptions); with the session of A alone after a
  failed one, at most 50.7 to 54.5 minutes, 0.85 to 0.91 GPU-hours. The four files, 10,313,924,812 bytes, are hidden
  behind the build and GPT-2 124M's session at 20.7 MB/s or more (derived).
- **B is of a session.** A request's SP1 proof still starts after its own tensor proof; B makes it beside the next
  request's. One request proved alone gains nothing from B: the plan's figures with A and B now say "a reply of a
  session of five" and "per request of a session of five", and it gives one request proved alone with A beside them
  (projected).
- **Tests**: `tests/m20/test_m43.py` (22 tests: the download from local addresses in byte ranges and in one stream,
  each file held to its SHA-256 and no address printed; the census and the session with stand-ins whose lines are
  rendered from `card.rs` and `memory.rs`, each stop for its reason, the session ended at once where a proof differs, a
  session that fails by itself told apart (2), the order `after` without the overlap's check; the card freed; the
  plan's section 5 on changed copies of the record, the fallback's session added),
  run by `scripts/m20-local.sh`'s part 4. Llama 3.1 8B is Meta's model, released under Meta's Llama 3.1 Community
  License Agreement; whoever runs `scripts/m30-setup.sh` is bound by it. No security claim.

## 20 Dec 2026: milestone M43's run on one H200

- **The run** (`scripts/m43-gpu.sh`, as `research/runs/M43-h200.md`'s section 5 planned): GPT-2 124M's session of
  M35's five requests of 512 + 512 tokens, every block held, then Llama 3.1 8B's of M42's five at the setting 21, both
  with A and B (`CARD_SP1=overlap`). Llama 3.1 8B's session did not fail, so its session with A alone did not run. The
  first two calls to make a machine found no H200 free; the third ran. The run's lines are in the record's section
  "The run on one H200, 20 Dec 2026", and `model/m43_h200.py` (new) derives its figures from them.
- **The bytes**: each of the ten tensor proofs and claims is the one of M42's run for the same request, byte for byte;
  each SP1 proof's public values are the claim, `C` and the description; the ten SP1 proofs verify on the laptop with
  `tensor-model-verify`, and three changed cases are refused, each for its reason (a refused case says nothing of
  changes that were not tried). The program is M37's.
- **A**: Llama 3.1 8B's `R` copy made once, in 12.469 s, and given to the four other requests, whose witness's inputs
  to the card took 0.152 to 0.172 s, against 45.707 s a request in M42's session (measured; another H200, no control).
- **B**: GPT-2 124M's four pairs took 0.882 of the same two proofs one after the other: B saves it 4.1 s a reply of a
  session of five, 9.4 %. Llama 3.1 8B's took 1.009: B costs it 1.7 s, 0.7 % (derived, from the session's lone
  proofs). Side by side, Llama 3.1 8B's tensor proof took 1.60 times its time alone and its SP1 proof 2.24 times; the
  card was 84.7 % in use in the tensor proof alone and 95.6 % side by side (derived from the samples), 25.8 s beyond
  the plan's higher bound of a pair, which counted nothing for the two processes' turns on the card.
- **A reply**: Llama 3.1 8B, c 250.0 s a reply of a session of five with the set-up marked, 5,798 times the benchmark's
  serving time (asserted) per request of a session of five, against 176.5 to 213.0 s projected; one request proved
  alone with A 258.2 s, 5,990 times (derived from the session's lone proofs). GPT-2 124M, c 39.2 s, projected 31.4 to
  40.1 s.
- **Memory and rental**: Llama 3.1 8B's session held at most 121,918 MiB of the card's 143,771 at a sample (derived);
  2,154 s billed, 0.60 GPU-hours, against 0.50 to 0.56 projected (measured); the four files downloaded in 53 s.
- **Tests**: `tests/m20/test_m43.py` holds `model/m43_h200.py` to the record and refuses five changed copies, each
  for its reason (24 tests); `scripts/test-all.sh`'s first step runs the script. Llama 3.1 8B is Meta's model,
  released under Meta's Llama 3.1 Community License Agreement; whoever runs `scripts/m30-setup.sh` is bound by it. No
  security claim.

## 21 Dec 2026: milestone M44, Llama 3.1 8B Instruct made ready for the benchmark's 8B rung, on the laptop

- **Why**: the inference-proofs benchmark's rung of Llama 3.1 8B (workload `l1-l31-8b-p512-o512`, at its commit
  `195e539`) serves Llama 3.1 8B Instruct, not the base model of M31 to M43; the adapter (a later piece) needs the
  model's file, `R` and description fixed first.
- **Download**: `scripts/m30-setup.sh 8b-instruct`, the exception of `CLAUDE.md` approved on 21 Dec 2026: the ten
  files of the copy the benchmark pins, each held to its size and SHA-256, 1,339 s, no token (measured). The four
  weight files and the index are Meta's bytes (Hugging Face's listing, 20 Dec 2026); the configuration and tokenizer
  files are the copy's own, and the converter reads none of the fields where they differ.
- **Conversion and R** (measured): converted twice, the same bytes, 8,038,383,436 bytes, SHA-256 `160e55c9...a5d5`;
  `R` `611d9569...0541` in 627.261 s, 8,154 MB at peak. GPT-2 124M's and Llama 3.2 1B's `R` on the laptop are those of
  M32's H200 machine; their ratios give 669 to 728 s on the benchmark's machine (projected, `model/m44_instruct.py`).
  The witness of a request of 16 + 16 tokens holds (51.2 s).
- **Bound** (derived, `model/m44_bound.py`): the census of the terms note's program, run on the 8B's description,
  gives D-026's expression, Q x 2^-100.25 + Q^2 x 2^-247.9 + e_SP1, no term under 100 bits; `SECURITY.md` states it,
  conjectured. The same program gives the note's 63 lines of section 12 for the three other models.
- **Not done here**: the benchmark's top-token fidelity check. Ten integer replies of 512 tokens at once did not
  finish on the laptop: with its memory shared, the 8 GB weights file was read again from the disk for each token.
  The check moves to the adapter's rehearsal on a rented machine, with the benchmark's own reference image.
- **Files**: `scripts/m30-setup.sh`, `descriptions/llama-3.1-8b-instruct.txt`, `model/m44_instruct.py`,
  `model/m44_bound.py`, `tests/stage4/test_m44.py`, `research/runs/M44-instruct-8b.md`; `CLAUDE.md`, `BUILDING.md`,
  `INTEGRATION.md`, `SECURITY.md`, `descriptions/README.md`, `CHANGELOG.md`. Llama 3.1 8B Instruct is Meta's model,
  released under Meta's Llama 3.1 Community License Agreement; whoever runs `scripts/m30-setup.sh` is bound by it. No
  security claim.

## 21 Dec 2026: milestone M44, the benchmark's fidelity check and the adapter's rehearsal on one H200

- **Why**: M44's section 5 was left to the rehearsal of the inference-proofs benchmark's adapter, where the
  benchmark's own reference image gives the reference's top tokens.
- **Rehearsal** (measured, section 8): the adapter at the fork's commit `77c9a126`, pinned to `7f02672`, on one rented
  H200 with 16 CPUs: the image built by the benchmark's command, the pinned model downloaded without a token, `commit`
  1,228.2 s with `R` 643.1 s (the laptop's root), a session of five with exit 0, five proofs of 1,276,797 bytes, each
  verified through the adapter in 0.054 s, and the three changed cases refused. By the benchmark's formulas (derived):
  259.5 s a reply with the set-up held in, 6,020 times serving; 479.1 s with the replies' writing.
- **Fidelity** (section 5): fifteen replies, the session's five and ten written on the laptop one at a time (318 to
  319 s each; the first prompt's, written again, is the first proof's, all 512 tokens); the benchmark's reference image
  gave the top tokens on the rehearsal's machine; 135 lines `SCORE`. `model/m44_instruct.py`: 97.323 % [96.42, 98.12],
  loop share 32.4 %; above the bar Q3_K_S (p = 0.000031) and T_upper, not T_green: "Mostly met" (derived). Its row's
  lines are now `source=run`, not `laptop`.
- **README**: Llama 3.1 8B's row (M43: 250.0 s a reply, 5,798x, 98.02 %), a bullet on the Instruct model, and the
  terms; `model/public.py` gains `m43_lines` and `--check` holds.
- **Release**: `release/v0.3.0/NOTES.md`, no asset. Llama 3.1 8B Instruct is Meta's model, released under Meta's
  Llama 3.1 Community License Agreement; whoever runs `scripts/m30-setup.sh` is bound by it. No security claim.

