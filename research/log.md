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

### Next

See `plan/ROADMAP.md`.

## 21 Nov 2026: decision, and the repository split into research and planning

- Decided: the first build is design 2 on GPT-2 124M; SP1 is the proposed zkVM, unconfirmed until its GPU
  prover licence is read (`plan/DECISIONS.md`, D-006; reasons for SP1 in `docs/04-zkvm-choice.md`).
- `docs/` now holds research only, with `docs/README.md` as the map and `docs/FAQ.md` for the questions
  already asked. `plan/` holds planning: architecture, build plan, the earlier candidate directions, and the
  prompts that start a research session and a build session.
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
  built or run (`research/evidence/sp1-findings.md`, section H). The documentation pages were fetched the
  same day; where a page and the source disagreed, the source was followed and the difference noted.
- Spike code in `spike/m0/`: three guests (read, sum and hash an input; check a hint; one field loop), a host
  command and tests. Tests for the field arithmetic were written first and compare every loop with 128-bit
  remainders.
- Every value a guest commits is compared with a native computation: input length, byte sum, SHA-256 digest
  (the host uses the unpatched `sha2` crate), the verdict on a hint, each field result.
- Machine: Apple M4 Pro, 14 cores, 24 GB, arm64 macOS (printed at the top of the exit test's output). On
  this platform SP1 uses its portable executor.
- Derived and projected figures are printed by `python3 -I model/m0_sp1.py`, which reads its measured
  inputs from the transcript.

### Findings

1. **Licence (Q18 for SP1, settled).** SP1 and its GPU prover are "MIT OR Apache-2.0": root licence files,
   workspace manifest, all 19 GPU prover crates, and the prebuilt `sp1-gpu-server` binary, which the SDK
   downloads from the release page and which carries no other terms. Research use is allowed. No clause
   concerns benchmarks or publishing results. NVIDIA's CUDA and driver licences, which the proving host
   needs, do not mention benchmarks either. A reading of the texts, not legal advice. (Corrected later
   the same day: this reading of NVIDIA's driver licence missed its section 2.8, which limits GeForce
   drivers to hardware the user owns, outside data centres, and so bears on the rented GPU of milestone
   M5. See the entry "a limit in NVIDIA's driver licence that the M0 reading missed" below.)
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

- New: `spike/m0/`, `scripts/` (`test-all.sh`, `m0-exit-test.sh`, `install-protoc.sh`, `env.sh`),
  `model/m0_sp1.py`, `research/runs/M0-exit-test.md`.
- Decision D-007: SP1 is the first zkVM (P-4 settled). New pending decision P-8: how hints and weights are
  bound.
- Updated: `docs/04-zkvm-choice.md` (what M0 confirmed), `docs/05-open-questions.md` (Q18 for SP1, the Q2
  spike, Q3), `docs/02-designs.md` (notes beside two assumptions), `docs/06-sources.md`, `docs/README.md`,
  `docs/FAQ.md`, `plan/ARCHITECTURE.md`, `plan/BUILD-PLAN.md`, `plan/ROADMAP.md`, the two session prompts,
  `specs/SPEC-0002-checked-matmul.md` (two pointers; still Draft), `README.md`, `CLAUDE.md` (layout),
  `research/evidence/sp1-findings.md` (section H).
- `model/designs.py` and `model/model.py` are unchanged, and so is every figure they print. No estimate in
  `docs/01-baseline.md` or `docs/02-designs.md` was replaced.

### Not done, and limits

- No proof was generated. SP1's prover needs an NVIDIA GPU on x86-64 Linux; that is milestone M5.
- Timing and memory figures are from one laptop. Each is one run, except for the 100 MB cases that sum
  or hash, which have nine recorded runs each.
- The field loops are plain Rust; nothing was tuned, and the 32-bit side of Q2 was not measured.
- Only SHA-256 was measured as a hash.
- The crates published on crates.io at 6.10.0 were not diffed against the tag that was read.
- The licences of the other five GPU provers, and the terms of a GPU rental provider, were not read.
- Whether NVIDIA's driver licence allows the rented GeForce cards that the estimates assume is open
  (added with the last entry of 21 Nov 2026).
- Tested on arm64 macOS only.

### Next

Milestone M1, the integer GPT-2, after a go-ahead (`plan/BUILD-PLAN.md`).

## 21 Nov 2026: the M0 record corrected after an audit

An audit of the M0 branch found figures with no recorded source, and derived figures graded as measured.
The result of the exit test did not change. What was done, and what changed:

- **Recorded again.** `research/runs/M0-exit-test.md` was recorded again in fresh clones: the test suite
  four times (first run, once built, `--quick`, and a first run in a second clone), the exit test on its
  own, and a new script, `scripts/m0-extra-runs.sh`, which runs each 100 MB case five more times, runs
  the largest case with one gas worker and tries larger inputs. Every cycle count and PGU figure is the
  same as in the first recording. Wall times and memory are those of the new runs, so the figures that
  rest on them moved:

  | Figure | First recording | Now |
  |---|---|---|
  | executor speed with gas estimation, cycles per second | 5.9 x 10^7 to 9.6 x 10^7 | 6.1 x 10^7 to 1.0 x 10^8 |
  | executor speed without it (derived), cycles per second | 8.5 x 10^7 to 2.3 x 10^8 | 8.8 x 10^7 to 2.4 x 10^8 |
  | cycles in a two-hour run at the slowest rate (derived) | 4.2 x 10^11 | 4.4 x 10^11 |
  | design 2, full GPT-2 request, in the executor (projected) | 4 to 7 minutes | 3 to 7 minutes |
  | design 1, full GPT-2 request, in the executor (projected) | 161 minutes | 155 minutes |
- **Three figures replaced by recorded ranges.** The first text gave a peak footprint of up to 9.5 GB, a
  wall time of up to 8.7 s for the largest case, and about 10 % between repeated runs. They came from
  runs whose output was not kept. The nine runs of that case now in the transcript give 8.10 to 9.24 GB
  and 7.274 to 8.439 s, the slowest 16.0 % above the fastest; for the other cases the slowest is 0.4 to
  3.9 % above the fastest. The high figures belong to the exit test when it runs inside the test suite:
  there the case took 7.511 to 8.439 s with 8.27 to 9.24 GB, the largest directly after a build, against
  7.306 to 7.397 s with 8.10 to 8.21 GB in the five repeats of `scripts/m0-extra-runs.sh`. Why was not
  examined.
- **Grades corrected.** The 96 cycles and 76 PGU of reading (a difference between two runs), the per-byte
  and per-block rates, and the executor rate with gas estimation off are derived, and are now graded so
  wherever they are quoted. The rule is written at the top of the transcript and of `model/m0_sp1.py`:
  measured is what a command printed about its own run; derived is what `model/m0_sp1.py` computes from
  that.
- **Arithmetic moved into the script.** `model/m0_sp1.py` now prints: the effect of the derived
  hint-hashing rate on the GPT-2 design 2 estimate (+13 % at 10 instructions per other value, +6 % at 40);
  the PGU per cycle of the loops of the run (0.87 to 1.07, which the text had rounded to "0.9 to 1.1");
  2 x 24.00 = 48.00 cycles for a pair of products reduced at every step; the loop's own `addi` and `bne`;
  the share of first-touch memory rows in the PGU of each field loop (34 to 72 %, which the text had
  called "about half"); and the wall time and peak memory of every recorded run, with the range over
  repeated runs. One figure was wrong and is corrected: `plan/ARCHITECTURE.md` said the rate from M0 would
  add "about 15 %" to the design 2 figures. That percentage belonged to the earlier guess of 2.9 x 10^9
  cycles; for 2.67 x 10^9 it is 6 to 13 %.
- **Sizes, times and the machine now have commands.** The exit test prints the processor, the number of
  cores and the memory; both test scripts print their own wall time; the transcript records the installed
  sizes in bytes and the download sizes, the first run in a fresh clone (89 s and 104 s in two clones, of
  which Cargo reports 49.91 s and 1m 02s for compiling the spike with the SP1 SDK, crates already
  downloaded), the build output (1.6 GB as `du` prints it), a run once built (37 s) and a `--quick` run
  (2 s), and the largest process of each (7.49 GB, 8.33 GB and 0.82 GB resident). The first text said the
  first build takes "a few minutes" and that `--quick` needs "under 1 GB"; neither had a recorded run
  behind it.
- Changed: `model/m0_sp1.py`, `scripts/m0-exit-test.sh`, `scripts/test-all.sh`, new
  `scripts/m0-extra-runs.sh`, `research/runs/M0-exit-test.md`, the M0 entry above (the machine, findings 4
  to 6 and 10 to 12, the limits), `README.md`, `docs/02-designs.md`, `docs/04-zkvm-choice.md`,
  `docs/05-open-questions.md`, `docs/README.md`, `plan/ARCHITECTURE.md`, `plan/DECISIONS.md`,
  `plan/PUBLIC-RELEASE-CHECKLIST.md`, `plan/ROADMAP.md`, `research/evidence/sp1-findings.md` (H2, H3),
  `specs/SPEC-0002-checked-matmul.md` (a grade added beside one figure; still Draft),
  `spike/m0/README.md`. `model/designs.py` and `model/model.py` are unchanged, and so is every estimate
  they print.

## 21 Nov 2026: the licence section of the M0 transcript made repeatable

A second check of the M0 branch, made from clean checkouts by following only the written commands, could
not run four commands in section 1 of `research/runs/M0-exit-test.md`. They read the release archive of
SP1's GPU server and the text of three licence pages under the ignored `attachments/raw/m0-licence/`,
and the transcript said in prose where those files came from but had no command that made them. No
figure and no finding changed.

- **Section 1 recorded again**, in a fresh clone at commit `f5943a8`, as one block that starts from an
  empty `attachments/`. New in it: the line of SP1's source that builds the download address
  (`crates/cuda/src/server.rs:106 @d83ed91`), the `curl` line that fetches the archive from that
  address, the `curl` lines for the three pages, and the call of `research/evidence/scripts/htmltext.py`
  that turns each page into text.
- **Same values as the first recording** for every command the two share: the archive is
  141,003,249 bytes with SHA-256 `20ee4b96...1bdb` and lists one file, `sp1-gpu-server`, of
  263,979,648 bytes; the word "benchmark" occurs in none of the three texts (all measured, by the
  commands of that section). The pages fetched for the new recording were byte for byte the copies kept
  from the first session.
- **One command changed.** The `grep -c` line now ends in `| sort`. The first recording showed its three
  lines in an order that the system's `grep` does not produce; on the development machine the
  interactive shell runs ugrep under the name `grep`, and ugrep prints the three lines in an order that
  changes from run to run. With `| sort` both print the same.
- Changed: `research/runs/M0-exit-test.md` (the note on what was recorded when, and section 1),
  `research/evidence/sp1-findings.md` (H1: the address of the archive and a pointer to the commands).

## 21 Nov 2026: a limit in NVIDIA's driver licence that the M0 reading missed

A third check of the M0 branch found that the reading of NVIDIA's driver licence left out a section that
bears on the plan. The exit test of M0 is not affected: SP1's own licence is as summarised, and no GPU
was used. What is affected is the choice of GPU to rent at milestone M5, which is now an open item.

- **What was missed.** The M0 reading of NVIDIA's two licences looked for what they grant and for the
  word "benchmark". Section 2.8 of the driver licence
  (https://www.nvidia.com/en-us/drivers/nvidia-license/, text marked "v. February 25, 2025", fetched
  21 Nov 2026) says: "You agree that GeForce or Titan SOFTWARE: (i) is licensed for use only on GeForce or
  Titan hardware products you own, and (ii) is not licensed for datacenter deployment."
- **Why it matters here.** The plan prices the first proofs on rented RTX 5090 cards
  (`plan/ARCHITECTURE.md`, "Size and cost"), and the RTX 5090 is a GeForce product. A rented card is not
  owned by the one who rents it, and a rental host may count as a data centre. So section 2.8 may not
  license a GeForce driver for that set-up, although section 1.1 of the same licence allows "infrastructure
  you own or lease" in general.
- **What was done.** Both NVIDIA texts were read again for anything that limits where, or on what
  hardware, the software may run: the driver licence in full (sections 1 to 20), and the agreement and
  supplement of the CUDA licence in full; the third-party licences attached to the CUDA licence were only
  searched. Apart from the condition that the hardware be NVIDIA's (section 2.1 of each licence),
  nothing else of that kind was found. Section 2.7 of the driver licence forbids renting out the
  software or offering "commercial hosting services" with it, which concerns whoever offers a host, not
  this project. The CUDA licence has no clause on data centres, rented hardware or the product line of
  the card. The clauses are quoted in `research/evidence/sp1-findings.md`, section H1, and printed by a
  second block of commands in `research/runs/M0-exit-test.md`, section 1, recorded in a fresh clone at
  commit `02827a6`.
- **Not established.** Whether section 2.8 reaches the driver on a rented Linux host; who is bound there,
  the provider who installs the driver or the tenant who uses it; what counts as "datacenter deployment".
  The licence defines none of these. It may also depend on where the host's driver came from: the CUDA
  licence, which has no clause like section 2.8, says it applies to "the NVIDIA Display Driver" delivered
  with the toolkit as well. Nothing was asked of NVIDIA or of a lawyer, and this is a reading of the
  text, not legal advice.
- **The stop rule of M0 did not fire.** It reads "the GPU prover's licence does not allow this use", and
  the alternatives it names are other zkVMs. The limit is in the terms of NVIDIA's driver, not in SP1's
  licence. Whether the GPU provers of the other five zkVMs can run without that driver was not checked.
  This judgement is the build session's; the question behind it is one of direction and goes to the
  research session with the item below.
- **What follows for M5.** Before any GPU is rented, the choice of card is checked against section 2.8
  and the rental provider's terms are read. SP1's material names cards outside the GeForce line (the
  A100 and the H100 on its hardware page; "Hopper" and "Blackwell data center" among the examples in
  `sp1-gpu/README.md:13-14 @d83ed91`), and section 2.8 names only GeForce and Titan. For such a card
  neither the rental price nor the published SP1 rate in the GPT-2 estimates applies as it stands. No
  rental price was collected for one, and the measured SP1 rates on one are for the previous
  generation (SP1 5.2.3 on an L40S; `docs/01-baseline.md`, section 3.4). No estimate was changed:
  `model/designs.py` and every figure it prints are as before.
- **A smaller correction.** `docs/06-sources.md` called the driver licence an undated page and the
  transcript said the three pages carry no version number. The driver licence ends with the mark
  "(v. February 25, 2025)", and the CUDA licence is headed "Last updated: January 26, 2026"; both are now
  printed by the transcript.
- Changed: `research/evidence/sp1-findings.md` (H1: summary, the two NVIDIA readings, "What section 2.8
  means for the plan"; H6: a pointer), `research/runs/M0-exit-test.md` (the first paragraph, the note on
  what was recorded when, and section 1: the second block and the paragraph after "Two lines"), finding
  1 and the limits of the M0 entry above, `docs/04-zkvm-choice.md` ("Confirmed at milestone M0", "What
  would change the choice", "What is not known"), `docs/05-open-questions.md` (Q18),
  `docs/02-designs.md` (a note beside the rental price), `docs/06-sources.md`, `plan/ARCHITECTURE.md`
  (the M0 paragraph, a note under the cost table, risk 5), `plan/DECISIONS.md` (D-007: what it does not
  cover), `plan/BUILD-PLAN.md` (a stop rule for M5), `plan/ROADMAP.md` (a backlog item), `README.md`
  ("What has been run").

## 22 Nov 2026: milestone M1, the integer GPT-2

**The exit test passed and the stop rule did not fire.** `specs/SPEC-0003-integer-gpt2.md` is written
(Draft). The NumPy and the native Rust forward pass agree bit for bit on the 20 prompts. The fidelity
report is produced: the integer model has the float model's top token at 1,050 of 1,070 positions,
98.13 % (counts measured, percentage derived). Transcript with every command:
`research/runs/M1-exit-test.md`. The work was done on 21 and 22 Nov 2026. No zkVM, proof or GPU was
involved; these are measurements of this project's own programs on one laptop.

### Method

- Set-up first, and the ignore rules before any download: a Python environment under `convert/.venv`
  made by `uv` from a tracked lock file, GPT-2 124M from Hugging Face at a pinned revision as
  `model.safetensors` (never a pickle file) into the ignored `attachments/raw/gpt2/`, each file checked
  against a SHA-256 written in `scripts/m1-setup.sh`. PyTorch has a package for the system's Python 3.14,
  so no other interpreter was installed.
- Decision P-7 (reuse a published integer scheme or define one) was taken in two steps: a short look for
  a published scheme that fits, recorded in `research/evidence/integer-schemes.md`, then a scheme
  defined here (decision D-008). The look took about half an hour; that is an estimate of the time
  spent, it was not measured, and no document had set a time for it.
- The scheme was built in NumPy first, because fidelity is cheap to learn there. An attempt is a complete
  scheme measured on the prompt set against the published model run unchanged in PyTorch. The prompt set
  is 20 prompts written for this repository, 1,070 tokens; the calibration text of the converter is 12
  other passages, also written here, 761 tokens. Choices between attempts were made on the calibration
  text, not on the prompts.
- Tests before the Rust code: test vectors for each primitive, written with plain Python integers, and
  three small synthetic models with every logit from the NumPy reference. A second Python implementation
  in plain integers checks the NumPy one, since NumPy would not report an overflow.
- Rust: `crates/model` (`no_std`, no floating point, every matrix product behind one trait) and
  `crates/host` (the command `intgpt2`). They were written against the vectors and the synthetic models,
  then run on the real model.
- The transcript was recorded twice in fresh clones, at commits `5943b2d` and `f5b51f7`, following only
  the written commands. The second recording is the one in the file: between the two the exit test
  learnt to print its derived figures (`model/m1_runs.py`). Counts, digests and percentages were the same
  in both.
- Machine: Apple M4 Pro, 14 cores, 24 GB, arm64 macOS (printed at the top of the exit test's output).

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

### What was installed

Measured in the recorded run (transcript, sections 1 and 8), sizes as `du` prints them:

- `convert/.venv`, inside the checkout: NumPy alone 24M; with PyTorch, transformers, safetensors and what
  they pull in, 780M after the set-up and 815M after the tests had run. `uv` also keeps downloaded
  packages in its own cache outside the checkout; that was not measured.
- `attachments/raw/gpt2/`, ignored: six files, 531M, of which `model.safetensors` is 548,105,171 bytes.
- `out/`, ignored: the integer weights file, and after the exit test 244M in all.
- Nothing with `sudo`, nothing that costs money, no run near the two-hour limit.

### What changed in the repository

- New: `specs/SPEC-0003-integer-gpt2.md`; `convert/` (converter, NumPy reference, float reference,
  fidelity report, test generators, tests); `crates/model`, `crates/host` and the workspace files
  `Cargo.toml` and `Cargo.lock`; `tests/` (prompt set, vectors, synthetic models, recorded digests);
  `scripts/m1-setup.sh`, `scripts/m1-exit-test.sh`; `model/m1_products.py`, `model/m1_runs.py`;
  `research/runs/M1-exit-test.md`; `research/evidence/integer-schemes.md`.
- Changed: `scripts/test-all.sh` (steps 5 to 7 and 9), `scripts/env.sh`, `.gitignore`;
  `plan/DECISIONS.md` (D-008; P-7 leaves the pending list), `plan/BUILD-PLAN.md` (status),
  `plan/ARCHITECTURE.md` (what exists, the integer scheme, the size of the weights file, risk 1),
  `plan/ROADMAP.md`, `plan/BUILD-SESSION-PROMPT.md`, `plan/PUBLIC-RELEASE-CHECKLIST.md`;
  `docs/05-open-questions.md` (Q22 and "What milestone M1 measured"), `docs/02-designs.md` ("Why
  integers", the GPT-2 section, one row of the assumptions), `docs/03-prior-art.md` (a section on
  integer-only inference), `docs/04-zkvm-choice.md` and `docs/FAQ.md` (the size of the weights; a
  question on fidelity), `docs/README.md`, `docs/06-sources.md`; `specs/SPEC-0001-claim.md` (two pointers
  to the fidelity measure), `specs/SPEC-0002-checked-matmul.md` (a note that the built scheme's operands
  are wider than its int8 example; still Draft); `README.md`, `CLAUDE.md`, `attachments/README.md`,
  `research/evidence/README.md`.
- `README.md` had a table of run times of `scripts/test-all.sh` from milestone M0. The script now does
  more, so the table gives the times of the M1 recording; M0's own figures stay in its transcript.

### Not done, and limits

- One machine, arm64 macOS. The converter uses floating point and may write a weights file that differs
  in a few integers on another machine; this was not tried. The integer forward pass has no such step.
- The fidelity figure is from 20 short English prompts written here. It is not the fidelity figure of the
  inference-proofs benchmark and must not be compared with figures from it. No confidence interval, no
  longer text, no measure of the distance between the two probability distributions.
- The specification has not been read by a second person, and there is no third implementation yet.
- The search for a published scheme was short, and no paper was read in full.
- Nothing was measured about the cost of the scheme in a guest: no cycle count, no instruction count.
- Wall times are single runs.

### Questions of direction, for the research session

- What level of fidelity is acceptable, and on which measure and text (Q22). The 80 % is a working
  threshold of the build plan.
- Whether the weights file should stay one file bound by one SHA-256, now that its size and layout are
  known (P-8). It holds 4,525,008 bytes of int32 arrays besides the int8 matrices, and the embedding
  reads only the rows of the tokens that occur.
- Whether the fixed formats of queries, keys and values from a short calibration text are acceptable for
  a statement about arbitrary prompts, since a text outside their range is clamped without notice.

### Next

Milestone M2, the plain guest, after a go-ahead (`plan/BUILD-PLAN.md`).

## 22 Nov 2026: the M1 record corrected after an audit

An audit of the M1 branch, made from clean checkouts, found the faults in the record that are listed
below. None is in the programs, no measured figure changed, and the result of the exit test stands.
Nothing was recorded again except the output of one script, which takes nothing from the runs of this
milestone.

- **The bounds of SPEC-0003, section 9, now come from a script.** The section stated the largest
  magnitudes of the intermediate values in a table with no grade and no script, and finding 6 above and
  section 1 of the specification rest on them. `model/m1_products.py` now computes each bound from the
  constants of the specification, the limits of the header and the validity rules, prints it, and stops
  with an error if one does not fit a signed 64-bit integer. Section 9 quotes that output and grades it
  derived. What differs from the first text (`git show 3d27fd2:specs/SPEC-0003-integer-gpt2.md`):

  | | First text | Now (derived, `python3 -I model/m1_products.py`) |
  |---|---|---|
  | Rows | 12 | 20: added are the embedding sum, the sum behind the mean, `var`, `n[j]`, `o[j]`, `out[i]`, `x[t][j] + r[j]` and `S[j] * SCORE_M[h]` |
  | Embedding product (4.2) | 2^55 | below 2^62, because the row now includes the rounding term of `rshr`, at most 2^61; the product itself is below 2^55 |
  | `c[j] * inv` (4.3) | 2^57 | below 2^58, for the same reason |
  | `n[j] * G[j]` (4.3) | about 2^52 | below 2^52, from a stated bound on `n[j]` |
  | Input of `Quantise` plus rounding (4.4) | `o[j]` plus 2^29, no figure | below 2^44 |
  | The other figures | | the same power of two, as "below 2^n" or as the exact power |

  The bounds of the first text hold. The script also evaluates the bounds of the seven matrix products
  for every header the specification allows, and none is above 2^31 - 1 (derived); section 7 said so
  from the definitions alone. The rows of the table were listed by hand from section 4; the script
  checks the arithmetic, not that the list is complete, and section 9 says so.
- **One block of the transcript recorded again.** The output of `python3 -I model/m1_products.py` in
  section 7 of `research/runs/M1-exit-test.md`, in a fresh clone at commit `19eb664`. The lines the
  script printed before are unchanged; the new part follows them. The note at the top of the transcript
  says what was recorded at which commit. Between `f5b51f7`, where the rest was recorded, and `19eb664`,
  the only file changed that is not a document is that script (`git diff --stat f5b51f7 19eb664`).
- **`plan/ROADMAP.md` was stale.** Its phase table still said that M1 was next, while its backlog said
  that M1 had passed. The table now says that M0 and M1 passed and M2 is next.
- **Two sentences about GPT-2 were false as written.** `README.md` said the repository tracks nothing
  derived from the weights, and `tests/README.md` that nothing under `tests/` comes from GPT-2's weights
  or vocabulary files. Tracked are: SHA-256 digests of the downloaded files, of the integer weights file
  and of the converted model's logits and top tokens; the converted model's greedy replies to the 20
  prompts as token ids, which are content created with GPT-2; the token ids that GPT-2's tokenizer gives
  for this repository's own prompts and calibration text; and the counts of the transcript. Not tracked,
  as before: the weights, the vocabulary files, the integer weights file, the output of the float
  reference. Both files now say this. No tracked file was added or removed.
- **`docs/06-sources.md`: the M1 section stood inside the SP1 list.** The last two entries of the M0
  sources (the patched `sha2` crate of the spike's guest, `protoc`) and the line that points to the M0
  transcript came after the M1 heading and read as M1 sources. The M1 section now follows them.
- **Finding 9 above claimed more than was measured.** It said that 11 activations hit a clamp "by one
  unit" and graded the sentence measured. The program counts the values a clamp changed and does not
  record by how much. The finding now gives the count as measured and words the rest as the transcript
  does.
- **"About half an hour" had no grade.** The time spent looking for a published integer scheme was not
  measured. It is now labelled an estimate of the time spent in `docs/05-open-questions.md`,
  `plan/DECISIONS.md` (D-008), `research/evidence/integer-schemes.md` and the method of the M1 entry
  above. That entry also said the half hour was what `plan/ARCHITECTURE.md` asked; that document, as it
  stood before the milestone, asked for a published scheme to be reused if one fits and set no time, so
  the attribution is gone.
- Changed: `model/m1_products.py`; `specs/SPEC-0003-integer-gpt2.md` (sections 1, 7 and 9; still Draft,
  and no integer it defines changed); `research/runs/M1-exit-test.md` (the note on what was recorded
  when, and the last block of section 7); the M1 entry above (the method, findings 6 and 9);
  `plan/ROADMAP.md`; `README.md` ("Set up", and two lines that describe the script); `tests/README.md`;
  `docs/06-sources.md`; `docs/05-open-questions.md`; `plan/DECISIONS.md`;
  `research/evidence/integer-schemes.md`. `model/designs.py`, `model/model.py`, `model/m0_sp1.py` and
  `model/m1_runs.py` are unchanged, and so is every figure they print.

## 22 Nov 2026: milestone M2, the plain guest

**The exit test passed.** The guest's output equals the native output bit for bit on a request of
16 + 16 tokens; its cycle count is recorded: 24,147,804,228 cycles (measured); and its instructions per
multiply-add are set beside the 4.9 to 7 of `docs/01-baseline.md`: 7.010 in the products of an int8
matrix with activations (derived). Transcript with every command: `research/runs/M2-exit-test.md`. No
stop rule of `plan/BUILD-PLAN.md` applies to M2. Everything ran in SP1's local executor on one laptop:
nothing was proved, no GPU was used, and these are measurements of this project's guest program, not a
benchmark of SP1.

### Method

- Read first, at the installed release (SP1 6.10.0, commit `d83ed91`), in the clone kept under the
  ignored `attachments/raw/` and never built: the cycle tracker, the guest's input and output calls, its
  allocator, the execution report, the options of the executor and of `sp1-build`. What was read is in
  `research/evidence/sp1-findings.md`, section H8.
- Tests before the guest: the native reference of a request and its request file in `crates/host`,
  checked against a pass made position by position, and the encoding of a claim in `crates/claim`. Then
  the guest, against the native reference on the three synthetic models of `tests/fixtures/`, with the
  claims it must refuse. Then the real model.
- The guest computes with `crates/model` unchanged: no line of the forward pass was touched. It wraps the
  trait `Products` to put the markers of SP1's cycle tracker around every matrix product, so each cycle
  of the forward pass falls into a product or into the stretch after one.
- The request: the first 16 tokens of prompt `p01` of the tracked prompt set, and the greedy reply of 16
  tokens that the integer model itself writes to them, natively. Tracked as token ids in
  `tests/requests/gpt2-16x16.txt`.
- An estimate was printed before the guest was first run on GPT-2
  (`python3 -I model/m2_guest.py --estimate 16 16`): 2.39 x 10^10 to 2.42 x 10^10 cycles and 3.9 to 6.6
  minutes, from the dimensions, the 7 instructions of the inner loop as read in the guest's disassembly,
  and the rates of the M0 run. Two shorter requests, of 1 + 1 and 4 + 4 tokens, were then run to watch the
  executor's memory, and then the request of 16 + 16 tokens.
- The transcript was recorded in fresh clones, following only the written commands: sections 1 to 4
  (set-up, the exit test, its derived figures, the extra runs) at commit `d17e808`, which holds every
  program and script; section 5 (the whole test suite) at commit `da453ca`, which differs from it in
  documents only. The suite could not be recorded at the first commit, because one of its steps runs
  `model/m2_guest.py` on the transcript. Section 6 is that script's output on the finished file; it was
  produced when the file was put together, and then compared with what the script prints in a third
  fresh clone, at commit `f2ea571`, which holds the finished file: the same, line for line. In that clone
  the derived figures of section 3 are also the start of the script's output, and every script under
  `model/` runs. Machine: Apple M4 Pro, 14 cores, 24 GB, arm64 macOS (printed at the top of the exit
  test's output).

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

- **A projected figure changed in its third digit.** `model/m1_products.py` printed 1.63e+09 PGU for
  hashing the weights file in the guest. It had scaled two figures that `model/m0_sp1.py` prints rounded
  to three digits. It now takes the per-byte rates of the M0 run unrounded and prints 1.62e+09. The
  figure was quoted in `docs/05-open-questions.md` ("What milestone M1 measured") and in section 7 of
  `research/runs/M1-exit-test.md`; both now say 1.62 x 10^9. The block of the transcript was recorded
  again in a fresh clone at commit `d17e808`; every other line of it came out the same, and the note at
  the top of that file says so. No other figure of M1 changed.
- `model/m1_products.py` and `model/m0_sp1.py` import the count of hinted values from `model/designs.py`
  instead of repeating its formula; `model/designs.py` takes the request as parameters. Each of the
  three prints what it printed before, apart from the figure above.
- `scripts/m1-exit-test.sh` runs its commands with `pipefail`, and its check that SPEC-0003 says Draft
  now fails if it does not. `scripts/m1-setup.sh` links GPT-2's licence at the pinned commit.
  `.gitignore` covers `convert/build/` and `convert/dist/`. `convert/intgpt2/floatmodel.py` names the
  test that exists. `Cargo.toml` names the sections of `CLAUDE.md` by their titles.
- SPEC-0003, section 6, said that the commitment "binds" the configuration and every array. It now says
  "covers": the specification makes no security claim. Still Draft; no integer it defines changed.
- `plan/MASTER-SESSION-PROMPT.md` lists SPEC-0003, decision D-008 and the scripts of M1 and M2.
  `CLAUDE.md` says that `model/m1_products.py` also derives the bounds of SPEC-0003, section 9.

### What was installed

Nothing outside the checkout, and nothing with `sudo`. In a checkout that has run everything, as `du`
prints them (transcript, section 5): `crates/sp1/target` 1.4G, which is the SP1 SDK compiled once more,
now with its feature `profiling`, and `crates/guest/target` 188M. Cargo fetched the crates of the two new
lockfiles, and the patched `sha2` from its git repository, into its own cache outside the checkout; the
size of that was not measured. The SP1 toolchain, `protoc`, the Python environment and the GPT-2 files
are those of milestones M0 and M1. Nothing cost money. The longest single run was the request of
16 + 16 tokens, 245.79 s.

### What changed in the repository

- New: `crates/claim`, `crates/guest`, `crates/sp1`; `model/m2_guest.py`; `scripts/m2-exit-test.sh`,
  `scripts/m2-extra-runs.sh`; `tests/requests/gpt2-16x16.txt`; `research/runs/M2-exit-test.md`.
- Changed, programs and scripts: `crates/host` (request files, the native reference of a request, two
  commands); `Cargo.toml`, `Cargo.lock`; `model/designs.py`, `model/m0_sp1.py`, `model/m1_products.py`;
  `scripts/test-all.sh` (steps 8 and 11), `scripts/m1-exit-test.sh`, `scripts/m1-setup.sh`;
  `.gitignore`; `convert/intgpt2/floatmodel.py` (a comment).
- Changed, documents: `README.md`; `CLAUDE.md`; `crates/README.md`, `tests/README.md`;
  `docs/01-baseline.md` (section 5, the cross-check), `docs/02-designs.md` (the GPT-2 section and one
  row of the assumptions), `docs/04-zkvm-choice.md`, `docs/05-open-questions.md` (Q1, Q5, Q6 and "What
  milestone M2 measured"), `docs/06-sources.md`, `docs/README.md`, `docs/FAQ.md`;
  `plan/ARCHITECTURE.md`, `plan/BUILD-PLAN.md`, `plan/ROADMAP.md`, `plan/DECISIONS.md` (a note under
  D-008 and one in P-8), `plan/MASTER-SESSION-PROMPT.md`, `plan/BUILD-SESSION-PROMPT.md`,
  `plan/PUBLIC-RELEASE-CHECKLIST.md`; `specs/SPEC-0003-integer-gpt2.md` (section 6: one word, and where
  the commitment is computed; sections 2, 11 and 12), `specs/SPEC-0001-claim.md` (open points); `research/evidence/sp1-findings.md`
  (section H8), `research/evidence/README.md`, `attachments/README.md`; `research/runs/M1-exit-test.md`
  (one block and its note).
- `model/designs.py`, `model/model.py`, `model/m0_sp1.py` and `model/m1_runs.py` print what they printed
  before. No guess in `model/designs.py` was replaced: what M2 measured is another kernel on other
  operands than its design 1 estimate assumes, and a first figure, from another guest, for its
  instructions per nonlinear value.
- `README.md` had a table of run times of `scripts/test-all.sh` from milestone M1. The script now does
  more, so the table gives the times of the M2 recording; M1's own figures stay in its transcript.

### Not done, and limits

- Nothing was proved. Cycle counts and prover gas are what SP1's executor reports.
- One request, 32 positions, one machine. Wall times and memory are single runs.
- The request of 512 + 512 tokens was not run in mode plain; its figure is a projection.
- The guest was not tuned: the inner loop is as the compiler left it, the order of the loops is position
  by position, the weights are hashed with SHA-256 as drafted. No unrolled, blocked or packed variant
  was built, so nothing here says what a tuned design 1 would take.
- SP1's cycle tracker gives cycles, not gas. How the prover gas divides between products and the rest
  was not measured; one line of the derived figures prices the weights hash at the M0 rate.
- The guest build is not pinned to the point of a reproducible program identity.
- The public values hold a digest of the logits that only the tests need. A prover would drop it.
- The forward pass also runs at the position of the last reply token, which the statement of SPEC-0001
  does not need: one position of 32 here.
- The encoding of the claim is the one of this build; SPEC-0001 still leaves it open.

### Questions of direction, for the research session

- Whether design 1, as the baseline that design 2 is compared with, should stay the loop as compiled, 7
  instructions per multiply-add, or be given the hand-unrolled loop of its estimate, 4.875. It changes
  the ratio of design 2 to design 1 that the build is meant to measure, not design 2.
- Whether the mode belongs in the public values, as built, and whether the forward pass should skip the
  last reply position.
- P-8 is still open: the guest hashes the weights with SHA-256, 7.0 % of this run's reported gas at the
  M0 rate (projected).

### Next

Milestone M3, the checked guest, after a go-ahead (`plan/BUILD-PLAN.md`).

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

- Read first, at the installed release (SP1 6.10.0, commit `d83ed91`), in the clone kept under the
  ignored `attachments/raw/` and never built: where an input buffer lands in the guest's memory and how it
  is aligned, the limits of the input region and of the guest's memory, what happens when a guest reads
  past its input, how `SP1Stdin` takes a buffer, and the memory limit of the portable executor. What was
  read is in `research/evidence/sp1-findings.md`, section H9.
- Tests before the guest. A second implementation of the check in plain Python integers and hashlib
  (`convert/intgpt2/checkref.py`) wrote the vectors `tests/vectors/check.txt` and, with the NumPy forward
  pass, the digests of the hints of every request of the synthetic models
  (`tests/fixtures/*.hints.txt`); it also runs mode checked as a whole on those models. Then
  `crates/check` against the vectors, then natively on the synthetic models, then the guest, then the
  real model.
- The estimate for the full request was made before it was run, by hand, from the rates of the first run
  of 16 + 16 tokens: about 2.2 x 10^10 cycles and four minutes in the executor (an estimate; no command
  recorded it). `python3 -I model/m3_checked.py --project`, written afterwards, prints the same method:
  2.286 x 10^10 cycles without the test digest (projected). The run then went up in steps, 64 + 64,
  256 + 256, 384 + 384 during development (not recorded) and 512 + 512, with the memory of the executor
  read after each.
- Recorded as at M2: the code was committed first (`2500e3c`), the exit test and the further runs were
  recorded in a fresh clone of that commit, the transcript and the documents were committed, and the
  whole suite was recorded in a second fresh clone. No program or script changed after the first commit.
  (Note added on 22 Nov 2026 with milestone M4: this item describes the first recording only. The
  build of the guest was corrected afterwards and the record made again twice, from commits `bbdcc00`
  and `5a35ee1`; the entry on the correction of M3 below has the account.)

### What was built

- `crates/check` (new; `no_std`, no unsafe code): arithmetic in the field 2^61 - 1 with lazy reduction in
  128-bit integers; the seed, a SHA-256 of a tag, the model commitment, the semantics identifier, the
  prompt, the reply and the digest of all hints; the challenge vectors, two per check, every entry drawn
  on its own from a hash of the seed and a label of the check; the check of a product with a weight
  matrix and the two attention checks with their running sums; `Checked`, the implementation of the
  trait `Products` that copies each result from the hints and checks it; the calls of the forward pass
  for a request; and `Recording`, which writes the hints. `crates/model/src/forward.rs` did not change
  and does not know about modes.
- State across the three calls of the forward pass: the pass over a weight matrix is made at the first
  product with that matrix and kept, and the running sum of a scores check and the per-position sums of
  a mix check go on from call to call (the tests count the regions: one pass per matrix).
- The guest in mode checked, in the order of `plan/ARCHITECTURE.md`: claim, weights and their hash, all
  hints and their hash, then the seed, then the forward pass with every product checked, the arg-max
  rule, the public values. It requires the exact number of hints and that all are used.
- `intgpt2 witness` and `intgpt2 check` (`crates/host`): the native run that writes the hints, in the
  same three calls as the guest, and the native run of the check. `intgpt2-sp1 execute --mode checked`.
- `specs/SPEC-0002-checked-matmul.md` rewritten as a description of what was built: the field, the two
  challenges, each check with the widths of its operands, the seed and the labels, the bounds, the
  order, encoding and number of the hints. Still Draft.
- `model/m3_checked.py` (figures of the runs), `model/m3_bounds.py` (the bound of every sum of the
  check), `model/guest_loops.py` (the inner loops of the built guest, from its disassembly).
- Nothing was installed for this milestone. `llvm-objdump`, which `model/guest_loops.py` calls, is part
  of the `succinct` Rust toolchain installed at M0.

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

`scripts/test-all.sh` has twelve steps now. New in it: the check in Rust against the Python vectors and
on the synthetic models, the same check a second time in Python, the host's witness and native check, the
guest in mode checked with the hints it must refuse, a build of `crates/check` for the guest target, the
scripts `m3_bounds.py`, `m3_checked.py` and `guest_loops.py`, and as step 12 the M3 exit test. Recorded in
a second fresh clone (`research/runs/M3-exit-test.md`, section 5; measured, one run each): the quick
tests take 146.43 s as the first run in a fresh clone, which compiles the SP1 SDK twice, and 16.06 s once
built; the whole suite takes 471.00 s once built, of which the M0 exit test printed 36 s for itself, the
M1 exit test 118 s, the M2 exit test 251 s and the M3 exit test 49 s. `--quick` skips the last four
steps: the full-size M0 runs and the M1, M2 and M3 exit tests. `scripts/m3-extra-runs.sh`, the runs up
to 512 + 512 tokens, is not part of the suite and took 653 s. (These are the times of the third
recording; the entry below says why there is more than one.)

One thing to know when reading older records: the M2 exit test now runs the guest of M3, whose mode plain
takes 24,116,716,849 cycles for the request of 16 + 16 tokens where the guest of M2 took 24,147,804,228
(both measured). A note at the end of the M2 transcript says so.

### What changed in the documents and scripts

- `model/designs.py` no longer holds guesses for the cost of the check, of the hints and of the other
  values of GPT-2. It reads the measured rates from the recorded run through `model/m3_checked.py`. Its
  formula for design 2 gained two terms, because the guest that was built does both: hashing the weights
  file and deriving the challenges. For GPT-2 it prints the measured run. For Llama 3.1 8B the rates of
  the check and of the hints are used as a projection (the field arithmetic and the hash are the same
  code), and the cost per other value stays the assumption of 5 to 40, with the GPT-2 figure shown
  beside it: Llama's other operations differ and it has no integer scheme. The guesses it replaced
  (15, 10^9, 1.5 x 10^10) are kept under the names `GUESS_...` for one purpose: `model/m0_sp1.py` and
  `model/m2_guest.py` report what was estimated at their milestones, and print the same figures as
  before. Some of their lines changed their wording; notes at the end of the M0 and M2 transcripts say
  which.
- Every old value that `model/designs.py` printed was searched for in the tracked files. The design 2
  figures for Llama 3.1 8B moved from the "1.5 x 10^5 to 2.7 x 10^5" that the documents had at the
  fastest published rate to 2.05 x 10^5 to 3.33 x 10^5, and the summary "about 10^5" to "2 x 10^5 to
  3 x 10^5": `README.md`,
  `docs/README.md`, `docs/02-designs.md`, `docs/FAQ.md`, `docs/explainer.html`. The GPT-2 figures moved
  from an estimate of 27 to 55 GPU-minutes at SP1's published rate to 47 minutes from the measured
  cycles: `docs/02-designs.md`, `plan/ARCHITECTURE.md`, `docs/FAQ.md`. Design 3 and design 4 figures did
  not change; a line with the GPT-2 cost per value was added to design 3.
- Updated for what M3 found: `docs/04-zkvm-choice.md` ("Seen at milestone M3"),
  `docs/05-open-questions.md` (Q1, Q2, Q3 and "What milestone M3 measured"), `plan/DECISIONS.md` (the cost
  of the working choice beside P-8, a note under D-008), `plan/ARCHITECTURE.md`, `plan/BUILD-PLAN.md`,
  `plan/ROADMAP.md`, the two session prompts, `plan/PUBLIC-RELEASE-CHECKLIST.md`, `crates/README.md`,
  `tests/README.md`, `convert/README.md`, `CLAUDE.md` (a section on `crates/check` and mode checked),
  `research/evidence/sp1-findings.md` (section H9).
- Carried over from the verification of M2 and corrected here: the 7 instructions per multiply-add and
  the cost per value are graded derived where a sentence called them measured (`plan/ROADMAP.md`,
  `plan/ARCHITECTURE.md`); the inner loop now has a command that prints it; the executor's memory in
  the M2 runs is described as single runs that vary, not as "stayed at 5.30 GB" or "does not grow"
  (`docs/04-zkvm-choice.md`, `plan/ARCHITECTURE.md`); the 9,854,525,072 bytes of the M0 case inside the
  M2 suite are beside the other figures for that case (`docs/04-zkvm-choice.md`); the rows of the cost
  table that assume rented RTX 5090 cards are named correctly (`plan/ARCHITECTURE.md`); `docs/README.md`
  describes `docs/04` by all it holds; the scripts print the rental price as used (its value stood here until 27 Nov 2026; D-014); the link to
  GPT-2's licence is to the pinned commit (`docs/06-sources.md`); the comment in `crates/model/Cargo.toml`
  is current; `README.md` says that a shell that does not read the profile needs `scripts/env.sh`.

### Not done, and limits

- Nothing was proved. Cycle counts and prover gas are what SP1's executor reports.
- No security argument, and no tamper test on GPT-2 124M: the wrong hints tried are on small synthetic
  models. The full set is milestone M4.
- One model, one machine. Wall times and memory are single runs.
- Design 1 was not run on the full request: the factor of 38.9 compares a projection with a measurement.
- Nothing was tuned: the loops are as compiled, the running sum of the scores check is reduced at every
  step (50 instructions per entry), the code outside the products is that of M1, the hash is SHA-256.
- SP1's cycle tracker gives cycles, not gas: the gas of the hashes is projected from the M0 rate, and
  how the rest of the gas divides was not measured.
- The guest build is not pinned to the point of a build that is the same on every machine. (This entry
  first said here that the program holds the path of its checkout and that the reported gas had been
  seen to differ between two checkouts, as an observation without a record. That was the fault the
  verification of the milestone then found; the entry below has the cause and the correction.)
- A failed check is a panic, exit code 1. SP1 uses exit code 3 for a prover's bad input. Not looked into.
- The public values still hold the digest of the logits that only the tests need: 3.94 % of the cycles of
  the full request.

### Questions of direction, for the research session

- P-8: how weights and hints are bound, now that the working choice is measured at over a third of the
  reported gas.
- Whether to tune what is not a product, the largest part of design 2 on this model, before M5.
- Whether the comparison with design 1 should use the loop as compiled or a tuned one (open since M2).
- Whether a failed check should halt with SP1's exit code for a prover's bad input, and what the exit
  code is to mean for a proof.
- Q8 and Q9: the security argument for the check, which the measurements do not touch.

### Next

Milestone M4, the tamper tests, after a go-ahead (`plan/BUILD-PLAN.md`).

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

**What was built for it.**

- Tests first: `crates/sp1/tests/program.rs`. Before the first step, a test that the program holds
  neither the repository root nor the home directory, cargo's home or rustup's home; it failed on the
  program as it was. Before the second step, tests that the program names the sources of the three
  crates by their place in the guest's workspace, that the three links are there, and that the package
  keys of the two workspaces are equal; they failed on the program of the first step.
- `intgpt2-sp1 program` prints the size and the SHA-256 of the guest's file. `scripts/m3-exit-test.sh`
  and `scripts/m3-extra-runs.sh` print that line, so a record names the program its figures belong to.
  After the first step the command also printed a digest of what the executor loads from the file,
  because the files still differed; the second step made that unnecessary and it was taken out.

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

**What changed in the documents.** The two gas figures and the wall times and memory of the runs,
wherever they were quoted: `README.md`, `docs/02-designs.md`, `docs/04-zkvm-choice.md`,
`docs/05-open-questions.md`, `plan/ARCHITECTURE.md`, `specs/SPEC-0002-checked-matmul.md` (one row of its
table of measurements; still Draft, nothing else in it changed) and this log; the run times of the suite
in `README.md`; the status of M3 in `plan/BUILD-PLAN.md`. `docs/05-open-questions.md` no longer says that
the executor's memory stayed under half of the machine's. New text: `crates/README.md` ("The guest
program and the folder of the checkout", and the guest's workspace in the table above it),
`research/evidence/sp1-findings.md` (section H10), a row in `docs/04-zkvm-choice.md` ("Seen at milestone
M3"), a row and a paragraph in `README.md`, risk 4 of `plan/ARCHITECTURE.md`, a section for milestone M3
in `docs/06-sources.md`, a note at the end of `research/runs/M2-exit-test.md`, and two sentences for
later build sessions in `plan/BUILD-SESSION-PROMPT.md`.

**Not done, and limits.**

- Not SP1's reproducible build, which compiles in Docker. Nothing was tried on another machine, another
  operating system or another build of the toolchain, and no verification key was computed: whether the
  program has one identity everywhere is still open (`plan/ARCHITECTURE.md`, risk 4).
- Why cargo's hash for a package outside the workspace depends on the folder was not read in cargo's
  source. That it did, and that it does not for the packages now inside, is what the builds show.
- The links are symbolic links in the repository. A checkout on a system that does not make them, as
  git on Windows may not, does not build the guest. Not tried.
- How many `StateBump` rows a run has is not in SP1's report, so the cause is what the source says and
  what the tests agree with, not a count of rows.
- The guests of `spike/m0` are built as before, and so was the guest of M2 in its record. Whether their
  gas figures depend on the folder in the last digit was not tried.
- `CLAUDE.md` was not changed. Its lines on the three workspaces still hold; they do not mention the
  links of `crates/guest`.
- Nothing was installed for this correction, and nothing cost money.

## 22 Nov 2026: milestone M3, one figure of the earlier recordings left in a note of the record

**What was wrong.** A further check of the record of M3, made from clean checkouts and not recorded in
this repository, found one figure in `research/runs/M3-exit-test.md` that the output recorded beside it
does not give. The notes of section 3 said that the request of 512 + 512 tokens is projected at 268 s in
the executor at the rate of the run of 16 + 16 tokens. That is what the first two recordings printed
(`git show f545b4f:research/runs/M3-exit-test.md` and `git show 12d8518:research/runs/M3-exit-test.md`,
the line "executor time at the rate of this run"). Each recording runs that request anew and takes the
rate from the wall time of its run, and the third recording prints 270 s (projected; the block above
the note, and `python3 -I model/m3_checked.py --project`). The note was not brought up to the third
recording with the block.

**Corrected.** The note now says 270 s. Nothing was run again and nothing else changed: no other tracked
file quoted the figure, and the scripts under `model/` read the lines that a run prints, not the notes.
`python3 -I model/m3_checked.py`, the same with `--project`, and `python3 -I model/designs.py` print the
same output before and after the change.

**Looked for more of the kind.** Every value of three or more digits that a recorded block of the first
or the second recording held and no recorded block of the third holds was searched for in the notes of
the transcript and in the other tracked documents and scripts. Besides this one, what it found is either
a place where the recordings are compared and named as such, or another figure that happens to have the
same digits, most of them figures of the earlier milestones; each was read. The search was made by hand
in this session and is not a script of the repository. It does not find a note that quotes a value
which changed in one block and still stands in another.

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

- Read first, at the installed release (SP1 6.10.0, commit `d83ed91`), in the clone kept under the
  ignored `attachments/raw/` and never built: how a panic of the guest ends, what the halt commits, how
  the executor takes the exit code and the guest's standard error, where the exit code enters the
  report, the exit code for a prover's bad input and the comment on what should use it, and which exit
  codes SP1's verifiers accept. File and line for each: `research/evidence/sp1-findings.md`, section
  H11.
- The reason is part of every test. A case passes only if the native run of the guest's steps refuses
  it for the expected reason, the guest ends with exit code 1, it commits no public values, and its
  panic is raised in the expected source file with the expected message, word for word
  (`stop_faults` in `crates/sp1/src/tamper.rs`). A test holds the harness to that: the same stopped run
  is held against other reasons (another position, another product, another block, the commitment, the
  count of the hints, the top-token rule) and must not pass for any
  (`a_stop_for_another_reason_does_not_pass`).
- Which check a changed hint must fail is not asked of the check. The order of the hints was written
  out a second time from `SPEC-0002`, section 8, and from nothing else (`Layout` in
  `crates/host/src/tamper.rs`); the index of a hinted value gives its product, block, head and
  position, and that check must be the first to fail. A test compares the order with the products the
  forward pass asks for, on every request of the synthetic models.
- The places were chosen natively before any guest run was spent on them: `intgpt2 tamper` makes the
  cases of a request and runs the guest's steps natively on each, in seconds. The cases are ordered so
  that the guest stops early in the cheap ones: a failed commitment stops it after 13.38 % of the
  cycles of an accepted run, a failed top-token rule after 98.83 % to 99.16 % (derived,
  `python3 -I model/m4_tamper.py`).
- Recorded as at M2 and M3: the code was committed first (`fd0884a`), the exit test and the blocks
  recorded again were recorded in a fresh clone of that commit, the transcript and the documents were
  committed, and the whole suite was recorded in a second fresh clone.

### What was built

- `crates/host/src/tamper.rs` (new): `Layout`, the order of the hints from the specification; `Reason`,
  the requirement of the guest that a run does not meet, with the message the guest must give for it;
  `Base::cases`, 29 cases made from a request the guest accepts; `native`, the guest's steps run
  natively on changed inputs, which names the first requirement that fails in the guest's order;
  `downstream`, the forward pass with every product taken from the hints and none checked, as three
  digests; `sweep`, which changes hinted values one at a time in four ways; a small seeded generator.
  Commands `intgpt2 tamper` and `intgpt2 sweep`.
- `crates/sp1/src/lib.rs`: every run captures the guest's standard error (SP1 hands over its last
  2 KiB through a channel) and `parse_panic` reads the file, the line and the message of a panic out
  of it. `Run::exit_code` returns nothing for a run without gas estimation (see "What was found").
- `crates/sp1/src/tamper.rs` (new): runs a case natively and in the guest and says what does not
  match. Command `intgpt2-sp1 tamper`, one `CASE` line per case with the change, the expected reason,
  the reason the native run found, what the guest did, and the cycles and prover gas the guest ran
  before it ended; a `TAMPER` line with the counts.
- Tests: `crates/host/tests/tamper.rs`, 11 tests, natively on the synthetic models;
  `crates/sp1/tests/tamper.rs`, 7 tests, in the guest (the counts are in the transcript, section 2).
- `scripts/m4-exit-test.sh`; step 13 of `scripts/test-all.sh`; `model/m4_tamper.py`.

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
  and 0 with it off, `crates/sp1/tests/tamper.rs`). The brief for this milestone suggested running the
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

`scripts/test-all.sh` has thirteen steps now. New in it: the native side of the tamper cases and the
sweep, in step 6, with overflow checks and optimised; the tamper cases and the sample in the guest, in
step 8; `model/m4_tamper.py` in step 1; and as step 13 the M4 exit test. `--quick` runs the tamper tests
on the synthetic models and skips the last five steps. The exit test, as the first run in a fresh clone,
took 814.34 s, of which the command that runs the 29 cases in the guest is 670.36 s, with a peak memory
footprint of 5.57 GB (measured, one run; `research/runs/M4-exit-test.md`, section 2; the GB derived). Recorded in a second
fresh clone (section 4 of that file; measured, one run each): the quick tests take 189.74 s as the first
run in a fresh clone, which compiles the SP1 SDK twice, and 45.43 s once built, where they took 16.06 s
at milestone M3; the whole suite takes 1294.56 s once built, of which the M0 exit test printed 37 s for
itself, the M1 exit test 120 s, the M2 exit test 270 s, the M3 exit test 65 s and the M4 exit test
755 s. Inside the suite, in the second clone, each of the 29 cases had the outcome, the cycles and the
prover gas it had in the first (a block of section 4 compares them).

### Corrections carried over from the verification of M3

Ten small items that the verification of M3 found and did not hold the milestone for. No recorded
output in `research/runs/` was edited; where a correction changed a line that a script prints, the
block was recorded again (`research/runs/M4-exit-test.md`, section 5) and a note added to the older
transcript.

1. `README.md` and `docs/README.md` gave design 2 for Llama 3.1 8B as 2 x 10^5 to 3 x 10^5 without
   the basis. They now say that this is at the fastest published prover rate, which its vendor reports
   of its own system (asserted), and give the range at SP1's published rate, 9 x 10^5 to 1.5 x 10^6
   (projected; both are lines of `python3 -I model/designs.py`).
2. Sentences that called a rate measured where the tables grade it derived from measured cycles:
   `docs/02-designs.md` (the introduction, the rows of its assumptions table, and the places that
   quote the 19.08 cycles per nonlinear value), `docs/explainer.html`, the M3 row of
   `plan/BUILD-PLAN.md`, two back-references in `docs/05-open-questions.md`, and the grade column of
   the design 2 row in `README.md`. They say "derived from the cycles measured" now.
3. `docs/02-designs.md` has, beside its table of GPU time per zkVM and beside its measured table, the
   sentence the other documents have: this is not a benchmark of those zkVMs, and none of them was run
   to produce it.
4. `docs/02-designs.md`, `docs/04-zkvm-choice.md` and the output of `model/m3_checked.py` stated as fact
   that a cycle of mode checked costs more gas because more of its instructions are multiplications
   and SHA-256 rows. The split of the gas was never measured: SP1 reports gas for a whole run. They
   now say what the figures show, 0.983 PGU per cycle for the rest of the short checked run with its
   three hashes taken out at the rate of the M0 run (projected), and call the cause an explanation
   that was not measured. The same script printed the line on mode plain with the guest of M3 twice;
   it prints it once and says two runs gave the same counts. The block is recorded again and
   `research/runs/M3-exit-test.md` has a note (its section 9).
5. `docs/04-zkvm-choice.md` gave the estimate of 1.3 x 10^10 to 2.6 x 10^10 cycles for design 2 in the
   present tense. It is labelled as the estimate before M3 now, with the measured 22,108,731,834
   beside it.
6. `plan/ARCHITECTURE.md` said that a false claim passes one check with probability about 2^-122, and
   that hashing the hints before deriving challenges is necessary for the check to be sound, while its
   own risk list says the word is not used. Both are worded as working assumptions of a Draft that
   claims nothing about the build.
7. This file, the first entry on M3: the item "Recorded as at M2" said the record was made at
   `2500e3c` and that no program or script changed after the first commit. A note in brackets marks it
   as describing the first recording.
8. `research/evidence/sp1-findings.md`, section H10, said that the guest's code crosses one boundary
   of 2^16 bytes and named `llvm-objdump -h` without recorded output. `python3 -I model/guest_loops.py
   --sections` now prints the section table and the count; its output is recorded
   (`research/runs/M4-exit-test.md`, section 5): the read-only data lies before the code, and one
   multiple of 2^16 lies inside the code (measured from the table; the count derived).
9. `docs/FAQ.md` said each of three reasons to stop has a stop rule in `plan/BUILD-PLAN.md`. The plan
   has none for the third, the security argument; the FAQ says so now. No stop rule was added.
10. `spike/m0/field/src/lib.rs`, line 5, spoke of the library that milestone M3 will build. It is
    reworded, with the same number of lines, and `scripts/m0-exit-test.sh` prints the cycles and the
    gas of the record of M0 afterwards: every `RESULT` line of the run, without its times, is a line
    of `research/runs/M0-exit-test.md` (recorded: section 5 of the M4 transcript).

Decision P-8 in `plan/DECISIONS.md` was not touched.

### What was installed

Nothing new. The record was made with the tools of milestone M0 and the set-up of milestone M1, which
downloads GPT-2 124M into the ignored `attachments/raw/gpt2/` of each clone.

### What changed in the documents and scripts

- New: `research/runs/M4-exit-test.md`; `crates/host/src/tamper.rs`, `crates/sp1/src/tamper.rs` and
  their tests; `scripts/m4-exit-test.sh`; `model/m4_tamper.py`.
- `research/evidence/sp1-findings.md`: section H11, how a guest that stops reaches the host, exit
  code 3, and what follows for M5 and M6.
- `specs/SPEC-0002-checked-matmul.md` (still Draft): what the guest says when a check fails
  (section 4.4); which of its requirements no input can reach (section 8); the tamper tests and what a
  tamper test cannot show (section 13); the open point on exit codes, with SP1's comment (section 14).
- `plan/DECISIONS.md`: P-9, pending, which exit code a failed check ends with. A new row; nothing
  decided.
- `crates/README.md`: why the guest stops and how the host reads it; the section "Tamper tests" with
  the table of cases. `tests/README.md`: the tamper tests add no data.
- `CLAUDE.md`: a section "Tamper tests (milestone M4)"; the lines of the layout; and one item that the
  correction of M3 left out, on the three symbolic links of `crates/guest`,
  `crates/sp1/tests/program.rs` and the `PROGRAM` line. For the owner to review.
- Status and results: `README.md` (status, "What has been run", repository map, how to run the tests,
  run times), `docs/README.md`, `docs/02-designs.md`, `docs/04-zkvm-choice.md` ("Seen at milestone
  M4"), `docs/05-open-questions.md` (Q24, "What milestone M4 showed"), `docs/06-sources.md`,
  `docs/FAQ.md`, `plan/ARCHITECTURE.md`, `plan/BUILD-PLAN.md`, `plan/ROADMAP.md`,
  `plan/MASTER-SESSION-PROMPT.md`, `plan/BUILD-SESSION-PROMPT.md`.
- Notes in `research/runs/M2-exit-test.md` and `research/runs/M3-exit-test.md`; nothing recorded there
  was changed.
- `model/designs.py` was not changed: this milestone measures none of its guesses, and its output is
  the same before and after.

### Not done, and limits

- Nothing was proved. Whether a proof of a tampered run can be made, what it would look like, and that
  a verifier rejects it, is M5. Everything said here about proofs and verifiers was read in SP1's
  source, not run.
- No security argument. The changes tried are small steps and values from a seeded generator that
  knows nothing of the challenges. A tamper test cannot show that no wrong value passes.
- One request on GPT-2 124M, of 16 + 16 tokens. The request of 512 + 512 tokens was not tampered with.
- One change per case, apart from the claim about another model.
- The claims the guest refuses before it reads a hint (another semantics identifier, bytes that are not
  a claim, a token id outside the vocabulary, too many positions, a weights file that is not valid)
  are tested with their messages on a synthetic model, not on GPT-2 124M.
- The guest's message for the top-token rule does not say which reply token failed; the native run
  does. The guest was not changed for it.
- One machine, one operating system. The messages of a panic are read as SP1 6.10.0 and the Succinct
  Rust toolchain of that release write them; another release may write them otherwise, and the tests
  would then fail rather than pass by mistake.
- The time this milestone took was not measured.

### Questions of direction, for the research session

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

Milestone M5, the first real proof, after a go-ahead with a stated cost (`plan/BUILD-PLAN.md`). Before
any GPU is rented: the choice of card against section 2.8 of NVIDIA's driver licence and the rental
provider's terms (the stop rule of M5). Before the program identity is fixed: P-8 and P-9.

## 22 Nov 2026: milestone M4, summary sentences of the tamper tests reworded after its verification

**What was wrong.** A check of the record of M4, made from clean checkouts and not recorded in this
repository, found summary sentences that give the result of the tamper tests as a rule about the guest,
of the form "a changed weight, prompt token, reply token or hint makes it stop, for the reason it
should". The record holds something narrower: a list of cases, 27 changed inputs on GPT-2 124M, each of
which the guest refused for the expected reason (measured; `research/runs/M4-exit-test.md`, section 2).
Each of the sentences had its limit in the same or the next paragraph, and none claimed a security
level; the form was still that of a rule. One of them, in `plan/ARCHITECTURE.md`, said that each of
the guest's requirements stops it on GPT-2 124M. The cases there reach the commitment, the two
requirements on the count of the hints, the check, at the places the cases name, and the top-token
rule. They do not reach the other requirements of the list in `crates/README.md`, "What the guest
does": that the first input is a claim, that it names the semantics `intgpt2-v1`, that the file is a
valid weights file, and that token ids and the number of positions are ones the model accepts. Those
are tested on a synthetic model, each with its message (`every_refusal_of_a_claim_says_why` in
`crates/sp1/tests/tamper.rs`).

**Corrected.** The sentences now say what was run: in each of the 27 cases tried the guest stopped for
the reason the change implies, and that shows nothing about changes that were not tried. Where:

- `README.md`, the status paragraph.
- `docs/README.md`, item 10 of "The research in ten lines".
- `docs/02-designs.md`, the paragraph on what engineering is left.
- `docs/05-open-questions.md`, the opening paragraph; and under "What milestone M4 showed", "Not done",
  the item on what was not run on GPT-2 124M, which now says which requirements the cases reach, adds
  the weights file that is not valid, and says "a synthetic model" where it said "the synthetic
  models": the test of the messages reads one of them.
- `docs/FAQ.md`, "What happens when the guest is given something false?": the answer begins with the
  cases that were tried and is in the past tense, with the count of cases beside each kind of change.
- `plan/ARCHITECTURE.md`, the opening paragraph; and after "Data flow" the paragraph that began "Shown
  at milestone M4", which now names the requirements that were run on GPT-2 124M and those that were
  not, with its list of steps in the past tense. The list said of a changed hinted value that the
  check of its place fails "and no other"; the guest stops at the first check that fails, so it now
  says that the check which failed was the one of that place and that the guest named it.

Nothing was run again. No program, script, test or recorded block was changed, and no figure: the
count of 27 and the counts by kind of change, 3, 3, 6 and 15, are the ones the documents already
quoted, as `python3 -I model/m4_tamper.py` prints them from the record ("expected to be refused: 27";
"weight 3, hint 15, prompt 3, reply 6"). That script, the same with `--control`,
`python3 -I model/m3_checked.py` and `python3 -I model/designs.py` print the same output before and
after the change.

**Looked for more of the kind.** The tracked documents were searched for sentences on the tamper tests
with the words "stops", "makes it stop", "makes the guest fail", "for the reason it should", "says
why" and "says which", and each was read. Left as they are: the tables of results in `README.md` and
`docs/05-open-questions.md`, the row of M4 in `plan/BUILD-PLAN.md`, the table of cases in
`crates/README.md`, the earlier entry of this log and the transcript, which give the cases with their
counts; sentences that state what a case must do to pass, or the question the tests asked; and the
four clauses of the exit test as `plan/BUILD-PLAN.md` words it and `scripts/m4-exit-test.sh` prints
it, each with the count of its cases. The script was not touched, so the record stands as recorded.
The search was made by hand in this session and is not a script of the repository.

## 22 Nov 2026: milestone M5, part A: the first proof of a synthetic model, the verifier, the scripts for the GPU machine

Part A of M5 is everything that can be done before a GPU is rented: on one laptop, at no cost. **Passed, as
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
6. **The stop rule of M5 did not fire.** The check it asks for is recorded, not decided by it: an NVIDIA L40S
   is a data-centre card in NVIDIA's own table, section 2.8 of the driver licence names GeForce and Titan
   and is read as not reaching it, and the rental provider's terms were read in full from a saved copy. Not
   legal advice, and not an approval: only the owner gives that
   (`research/evidence/sp1-findings.md`, section H13, with what was not established).
7. **Read about the GPU machine, not run** (section H12): SP1's executor on x86-64 Linux keeps the guest's
   memory and a ring of about 1.43 GiB (SP1's comment) in `/dev/shm`, so the container must be started with
   a large one; the client fetches the GPU server without checking it and gives it one second to open its
   socket (the scripts fetch it first and check it, and start one beforehand if the first try fails); the
   released server was built with CUDA 12.8.1, needs `libcudart.so.12` and glibc 2.34, and holds
   the string of the L40S's compute capability, `sm_89`.

### What was built

- `crates/sp1`: the commands `prove`, `prove-elf` and `vkey` (`src/prove.rs`), the feature `cuda`,
  `tests/prove.rs`, a test in `tests/program.rs`. `crates/verifier`: the library, the command
  `intgpt2-verify`, `program.txt`, tests without and with real proofs. The guest program did not change.
- `scripts/m5-exit-test.sh`, `m5-guard.sh`, `m5-bundle.sh`, `m5-gpu-setup.sh`, `m5-gpu-run.sh`;
  `scripts/test-all.sh` has two more steps. `model/m5_proof.py`. `tests/m5/`: tests of the scripts and of
  that script on made-up input that says so.
- The bundle was made, unpacked and built here, the CUDA prover compiled (it cannot run on this machine), the
  set-up script's decisions were tried on made-up `nvidia-smi` output, and the run script was run in full
  with the CPU prover and a stand-in for `nvidia-smi`.

### What was installed

Nothing outside the clones beyond one crate in cargo's cache, `sp1-cuda` 6.10.0 (196K as `du` prints it;
transcript, section 5). Downloaded into ignored folders and not run: SP1's GPU server archive, `rustup-init`
1.29.0 for Linux, NVIDIA's CUDA runtime package 12.8.90, and the pages named in section H13.

### What changed in the documents and scripts

- New: `research/runs/M5-exit-test.md`; sections H12 and H13 of `research/evidence/sp1-findings.md`.
- Status and results: `README.md` (status, "What has been run", repository map, "Set up, M5", how to run
  the tests, run times), `docs/README.md`, `docs/02-designs.md`, `docs/04-zkvm-choice.md`,
  `docs/05-open-questions.md` (Q18, "What part A of milestone M5 showed"), `docs/06-sources.md`,
  `docs/FAQ.md`, `plan/ARCHITECTURE.md` (what exists, the verifier, risks 4 and 5), `plan/BUILD-PLAN.md`
  (status, the stop rule), `plan/ROADMAP.md`, `plan/BUILD-SESSION-PROMPT.md`,
  `plan/MASTER-SESSION-PROMPT.md`, `plan/PUBLIC-RELEASE-CHECKLIST.md`, `crates/README.md`,
  `tests/README.md`.
- `plan/DECISIONS.md`: a note below P-8 and P-9 that part A was built with the working choices, and that
  changing either later means a new program identity. Their status is unchanged. For the owner to review.
- `CLAUDE.md`: a section "Proving and crates/verifier (milestone M5)" and the lines of the layout. For the
  owner to review.
- Small corrections carried over from the verification of M4: five places that gave 24,147,804,228 cycles or
  the ratio 7.41 beside the checked guest of M3 without saying that they are the plain guest of M2 now say
  so, with the like-for-like 7.40 (README, `docs/05-open-questions.md`, `docs/FAQ.md`, `docs/README.md`,
  `plan/BUILD-PLAN.md`; a sixth is in this log and stays). `model/designs.py` and `model/model.py` print two
  derived figures that only prose had, 5.5 x 10^10 cycles and 1.1 x 10^13 to 3.5 x 10^13 gas. The
  explainer's 143,000 instructions per token are labelled illustrative. `crates/README.md` says the verifier
  of milestone M5 where it said M6. No figure changed.

### Not done, and limits

- No proof of GPT-2, nothing on a GPU, nothing on Linux. What the scripts for the GPU machine do after their
  decisions was not tried.
- How the time and memory of SP1's CPU prover grow, and its memory with SP1's default numbers of workers,
  were not recorded.
- The verifying key was computed on one machine.
- No wrong proof that is meant to pass was attempted. The verifier was not read by a second person.
- The time this part took was not measured.

### Questions of direction, for the owner

1. **P-8 and P-9 before part B?** Changing either later means a new program, a new key and proofs made again.
2. **May the proving time of part B be published**, in view of the provider's clause on benchmarks (section
   H13)?
3. **The cost of part B.** The plan's money figures assume RTX 5090 cards. No price is recorded here.

### Next

Part B of M5, after a go-ahead with a stated cost: the bundle to the rented GPU machine, `scripts/m5-gpu-setup.sh`,
`scripts/m5-gpu-run.sh`, and the record in `research/runs/M5-exit-test.md`.

## 22 Nov 2026: milestone M5, part A, three corrections after its verification

Independent verifiers, working from clean checkouts, rejected the record of part A for three reasons. All three
are about what documents say. No program, script, test or recorded block was changed, no proof was made again,
and no figure changed: `python3 -I model/m5_proof.py` prints the same before and after. Section 8 of
`research/runs/M5-exit-test.md` is new and has what was run for this entry.

**1. A digest that another checkout does not reproduce.** The output of `prove-elf` in section 2 of the
transcript has the SHA-256 of the file of the M0 guest, the "other program" of the verifier's cases. It
depends on the folder of the checkout, and nothing said so. Built from one commit in two folders, the file has
the same size and differs in the table of symbols only; without it the two files are the same, and their
verifying keys are the same and are the recorded one (measured; transcript, section 8). `spike/m0` is as it
was at M0: it has nothing of what the correction of M3 did for `crates/guest` (section H10 of the SP1 findings,
last paragraph). Corrected: "How to read it" of the transcript, and `crates/README.md`. Not claimed: that the
key is the same on another machine. The program holds names of files under cargo's home, so it may not be.

**2. How the copy of the provider's terms was made.** The transcript said that the copy was saved by hand, and
section H13 of the SP1 findings said of "this build" that it fetched nothing from the provider. The build
session did not make the copy and had no ground for "by hand"; the words are withdrawn. The text that was read
is what `research/evidence/scripts/htmltext.py` makes of the page's HTML (transcript, section 8). H13 now says
what is said of the build session alone, and that how the copy was made is not recorded here.
`docs/06-sources.md` and `plan/BUILD-PLAN.md` follow; H13 no longer says that the owner rents by hand, and
`README.md` says of renting only that no script does it. "No rental price was collected" for another card than
the RTX 5090 was more than the repository can say of work outside it: `docs/02-designs.md`,
`docs/04-zkvm-choice.md`, `docs/05-open-questions.md` (Q18), `plan/ARCHITECTURE.md` and section H1 of the SP1
findings now say that none is recorded here. The earlier entries of this log stay as they were written.

**3. The provider's name, and a rental index.** Section H13, `plan/ARCHITECTURE.md`
(risk 5) and `plan/PUBLIC-RELEASE-CHECKLIST.md` said that no price of the provider is in this repository.
A rental index stood behind the money figures since the first research session: ethproofs makes it from the
RTX 5090 offers of a rental marketplace, as `research/evidence/crosscut-findings.md`, section 1.0, says.
(This sentence was reworded on 27 Nov 2026, at milestone M11: `plan/DECISIONS.md`, D-014.) The three places now
say what M5 adds and does not add. H13 has a paragraph on the index: where it
and figures computed from it stand, that the clause on prices covers derived values, and what was not
established. The checklist and `plan/ROADMAP.md` have a line for the owner's decision. The index itself and
every figure computed from it are unchanged.

### Left for the owner

1. **`CLAUDE.md`, "Proving and crates/verifier", the bullet on the scripts for the GPU machine** has the third
   fault too: it says that no document names a provider or a price and that the provider's name stands once.
   It was not changed in this round, because the rules file is the owner's to change. Proposed in place of its
   first sentence: "Scripts for the GPU machine: nothing in them contacts the provider, and none of them names
   a provider, a host, a key, an account or a price. Milestone M5 adds no price and no offer of the provider,
   and its name once, in `research/evidence/sp1-findings.md`, section H13 [...]." (The end of the proposed
   sentence, on a rental index, was taken out here on 27 Nov 2026: `plan/DECISIONS.md`, D-014.)
2. **How the copy of the terms was made**, if the repository should say it.
3. **The rental index**: whether it stays, is replaced or is taken out before the repository goes public.

## 23 Nov 2026: milestone M5, part A, two sentences corrected after the second verification

The second verification found two sentences that are not true as written. Documents only: no program, script,
test, figure or recorded block was changed.

1. **`CLAUDE.md`, the bullet on the scripts for the GPU machine** (item 1 of "Left for the owner" above). The
   sentence was added by this branch and was false. It now says what the scripts do not name, and what
   milestone M5 adds and does not add to documents; nothing it forbids of the scripts became allowed. The
   session that directs the build made this change, not the agent that declined to. **It is for the owner's
   review**, with the rest of the section this branch adds.
2. **The entry of 22 Nov 2026 on part A, item 3**, counted all 187 values of the statement inside the proof as
   changed and refused. 8 of those places are the digest itself and change nothing, as
   `docs/05-open-questions.md` says; at every other place the changed file was refused. The same sentence put
   the 440 places with one bit changed under "for the expected reason"; that test requires a refusal and names
   no expected reason (measured, as recorded; the line `REFUSALS changed proof: one bit` of the transcript). A
   correction stands in the entry. (The first version of this item, and of the correction, gave the number of
   places changed and refused, a difference that no script prints; it is taken out. Next entry.)

Items 2 and 3 of "Left for the owner" are open.

## 23 Nov 2026: milestone M5, part A, what the sweeps of the verifier's tests require

Fix round 2, after the second verification. Documents only: no program, script, test or recorded block was
changed and nothing was recorded again. `python3 -I model/m5_proof.py` prints the same before and after.

**1. The correction in the entry above, item 2, was not complete.** It gave a number no script prints, the
places of the statement that were changed and refused; what the record has stands instead, 187 places of which 8
change nothing (measured). And it named only the one-bit changes as refused without an expected reason. The same
is true of the places of the statement whose reason the test does not require, 138 in the record, all found with
the reason `proof` (measured), and of the encodings that do not read as the same proof. What each test requires
is now in "How to read it" of the transcript, as `crates/verifier/tests/real.rs` has it. The correction in the
entry of 22 Nov 2026 follows.

**2. Three more documents had the fault in a short form.** `plan/BUILD-PLAN.md` (status of M5),
`plan/ARCHITECTURE.md` and `docs/FAQ.md` said "each for the expected reason" of the changed proofs that were
tried, without saying which. They now say it of the cases at the command line, for which the exit test requires
the reason. `docs/05-open-questions.md` and the table of the transcript point to "How to read it". `README.md`
had it right: the cases for the expected reason, the sweeps "all refused".

**3. `CLAUDE.md` was not touched in this round.** It is the owner's to change, and no word of the owner on it is
in this repository. What the sentence that replaced the false one says was checked. The first command takes the
provider's name from section H13, so that this entry does not write it; the second prints how many lines of each
tracked file have it, the third how many lines that M5 adds have it, the fourth how many lines of the scripts for
the GPU machine have it:

```
$ name="$(sed -n 's/^\*\*The rental provider: \([^,]*\),.*/\1/p' research/evidence/sp1-findings.md)"
$ git grep -ciF "$name"
(two lines, one for each file that had it; taken out here on 27 Nov 2026: `plan/DECISIONS.md`, D-014)
$ git diff 354f6fa..HEAD -U0 | grep '^+' | grep -ciF "$name"
1
$ cat scripts/m5-bundle.sh scripts/m5-gpu-setup.sh scripts/m5-gpu-run.sh | grep -ciF "$name"
0
```

`354f6fa` is the last commit before M5. (A sentence on where the lines of the second file stood was taken out here on 27 Nov 2026: `plan/DECISIONS.md`, D-014.) The lines
that M5 adds to documents were also searched in this session, with patterns for amounts of money, addresses, keys,
accounts and offers, and every line found was read: each speaks of a price, an offer or an account, and none gives
one. That search is not a script of the repository. So the sentence holds as far as it was looked at. Two things
for the owner's review of it:

- The old sentence, read as a rule, held for every document and every milestone. The new one says of documents
  only what milestone M5 adds. Whether later milestones need the rule is the owner's decision.
- It was replaced by a session without the owner's word being recorded. `plan/PUBLIC-RELEASE-CHECKLIST.md` has
  a line for the approval.

## 23 Nov 2026: milestone M5, part B: the first proof of GPT-2 124M by this project

**M5 passed.** A compressed proof of the checked guest on GPT-2 124M, the request of 16 + 16 tokens, made with
SP1 6.10.0's CUDA prover on a rented GPU machine, is accepted by `crates/verifier` on the laptop, against the
model commitment that the repository records. Transcript: `research/runs/M5-exit-test.md`, part B. Derived and
projected figures: `python3 -I model/m5_proof.py`.

**No security claim is made.** It is one proof of one request. Nothing follows for the request of 512 + 512
tokens but a projection, and nothing about changes that were not tried.

### Who did what

The proofs were made on 22 Nov 2026 (UTC) by the session that directs the build, on a machine it rented. The
build session that writes this rented nothing, paid nothing, contacted nothing and has no GPU; it read the
logs and the proof files that were copied off, verified the proofs here and recorded the result. No price, no
cost and no go-ahead is recorded in this repository. The commands that ran on the GPU machine cannot be run
again without one.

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

### Incidents, as the directing session reports them

- A first machine was rented and given back because its SSH server refused the key.
- Calling the provider's API to keep a running instance alive restarted its container. No data was lost.

### What was built here

- `scripts/m5-gpu-verify.sh`: verifies on this machine a proof that was copied off a GPU machine, against
  the recorded commitment, and ten changed cases for their expected reasons. `tests/m5/change.py` takes a
  proof, a request and a folder as well as the folder of the exit test; with that folder it gives what it
  gave (compared byte for byte on one proof).
- `model/m5_proof.py` reads the tables of samples of `scripts/m5-gpu-run.sh` and more than one file; on the
  transcript of part A it prints what it printed. `tests/m5/`: tests of both, and of a made-up proof file.
- `intgpt2-sp1 prove` with SP1's mock names the mock in the line about its file (it said "a compressed
  proof"). Host side only: the guest program is the one of the record of M3, same file, same `PROGRAM` line.
- Comments of the scripts for the GPU machine say which run of them is recorded; that of `m5-bundle.sh` says
  what the bundle is for.

### What changed in the documents

- `README.md` (status, what has been run, set up, tests, what is tracked), `docs/README.md`,
  `docs/02-designs.md` (the new part "Design 2, proved once", the assumption on published rates, "were not
  reached" for "were not met"), `docs/04-zkvm-choice.md` ("Seen at part B of milestone M5"),
  `docs/05-open-questions.md` (Q4, Q18, "What part B of milestone M5 showed"), `docs/06-sources.md`,
  `docs/FAQ.md`, `docs/explainer.html` (two sentences), `plan/ARCHITECTURE.md`, `plan/BUILD-PLAN.md`,
  `plan/ROADMAP.md`, `plan/DECISIONS.md` (notes under D-007 and under P-8 and P-9, which stay pending),
  `plan/MASTER-SESSION-PROMPT.md`, `plan/BUILD-SESSION-PROMPT.md`, `plan/PUBLIC-RELEASE-CHECKLIST.md`,
  `crates/README.md`, `tests/README.md`, `research/evidence/sp1-findings.md` (a note at the end of H12; in H13
  the compute capability is cited to H1, where it is, and not to H6).
- `model/designs.py` was left as it was: it has no place for a measured proving rate, and no design figure
  depends on this one. `docs/01-baseline.md` likewise; what part B measured belongs to milestone M6's update
  of it.
- The README had a note that the bundles of 64 + 64 and 512 + 512 tokens were not tried. They were: the first
  for the run on the GPU machine, and all three here (transcript, section B6).

### Left for the owner

1. **`CLAUDE.md` was not touched, and six places in it are stale or incomplete.** It is the owner's file, and
   no message of an agent may authorise a change to it. Proposed, and not applied:
   - Layout, the bullet "There is a guest program": in place of its last two sentences, "Since milestone M5
     there is a command that proves mode checked and a verifier. Proved: a run on a synthetic model, on a CPU
     (part A), and GPT-2 124M on the request of 16 + 16 tokens, on a rented GPU machine (part B). The full
     request of 512 + 512 tokens has not been proved."
   - "Proving and crates/verifier", first paragraph: in place of "part B, on the rented GPU machine, is to
     prove the request of 16 + 16 tokens on GPT-2 124M", "part B, on the rented GPU machine on 22 Nov 2026,
     proved the request of 16 + 16 tokens on GPT-2 124M with SP1's CUDA prover, and
     `scripts/m5-gpu-verify.sh` verifies that proof here".
   - the bullet "A proof is not tracked": add that the proof of part B is kept outside git.
   - Layout, the bullet on `scripts/`: add `m5-gpu-verify.sh`, which verifies here a proof that was copied off
     a GPU machine.
   - the bullet "Scripts for the GPU machine": "What only the GPU machine can try and was not tried there is
     marked as not tried", in place of "What only the GPU machine can try is marked as not tried".
   - the bullet "Decisions P-8 and P-9": "Parts A and B were made with the working choices".
   The statement that M5 adds no host, key, account, price or offer to any document still holds after part B;
   the list of files that have the provider's name is as it was.
2. **May the proving time be published**, in view of the provider's clause on benchmarks (section H13 of the
   SP1 findings)? It is in this repository now, so the answer is due before the repository goes public
   (`plan/PUBLIC-RELEASE-CHECKLIST.md`).
3. **P-8 and P-9**, still pending. Changing either now also refuses the proof of GPT-2 124M.
4. **What limits the rate on a GPU machine** (item 6): a question of direction, for the research session.

### Next

M6: the full request of 512 + 512 tokens, with what it needs, after a go-ahead with a stated cost.

## 23 Nov 2026: milestone M5, part B, what the record says of CLAUDE.md, and one sentence of the explainer

Fix round 1 of part B, after independent verifiers worked from clean checkouts. They repeated what can be
repeated by command and named two faults, both of words. Documents only: no program, script, test or recorded
block was changed, nothing was recorded again, and no figure changed. `python3 -I model/m5_proof.py` prints the
same before and after.

**1. Part B was marked as passed although one thing it was asked for is open.** It was asked that the documents
no longer say that no proof of GPT-2 exists. `CLAUDE.md` still says it, in the two places the entry above names
("Left for the owner", item 1). The transcript said so in its table and "passed" above it. **`CLAUDE.md` was not
changed in this round either**: the file is the owner's, and the task that asked for this fix came from another
agent, whose word does not give leave to change it. What was corrected is the record. The result of part B in
`research/runs/M5-exit-test.md` now says that the exit test of M5 in `plan/BUILD-PLAN.md` is met, that (1) to (3)
are met and that (4) is open in that one file. `plan/BUILD-PLAN.md` (status of M5), the repository map of
`README.md` and a new line of `plan/PUBLIC-RELEASE-CHECKLIST.md` say so too; the line of the checklist names the
places that follow when it is settled. The entry above says "M5 passed"; that is about the exit test of
`plan/BUILD-PLAN.md`.

Whether "the documents" was meant to cover `CLAUDE.md` is not known here. It is read as covering it: the file is
tracked and will be public, and what it says is wrong.

Where the words still stand, searched at the state this entry is committed with:

```
$ git grep -c -i -E 'no (proof of GPT-2|GPT-2 proof)|is to prove the request' -- ':!research/log.md'
CLAUDE.md:2
docs/05-open-questions.md:1
plan/PUBLIC-RELEASE-CHECKLIST.md:1
research/runs/M5-exit-test.md:3
```

Only the two lines of `CLAUDE.md` are wrong. The line of `docs/05-open-questions.md` is in the list of what
part A did not do and points to part B. Of the three lines of the transcript one is in the limits of part A, as
of 22 Nov 2026, and two, like the line of the checklist, speak of this point.

**2. `docs/explainer.html` said that no figure on the page was measured on a GPU.** Two points on its cost ladder
are marked as measured by the inference-proofs benchmark, one of them on Llama 4 Maverick, and the page also
leans on prover speeds that others measured. The sentence, added at part B, now says "by this project", speaks
of the design figures only, and says whose the two points are.

### Left for the owner

1. **The edit of `CLAUDE.md`**, or the word that it is not wanted. The words proposed are in the entry above and
   are unchanged.

## 23 Nov 2026: milestone M5, part B, the proof of 64 + 64 tokens

Fix round 2 of part B, after a second independent verification. It named one fault of the record, below, and the
open point of `CLAUDE.md` once more ("Left for the owner").

**The documents said that one request of GPT-2 had been proved, and there were two.** The session that directs the
build made a second run on the rented GPU on 22 Nov 2026 (UTC), after the one that is recorded: the smallest proof
again, and the request of 64 + 64 tokens. Its files were copied off after the first ones and the record did not have
them. They are recorded now: `research/runs/M5-exit-test.md`, section B9, at commit `3a639ff`, with the log and the
tables of samples whole. The exit test of M5 does not ask for that proof; nothing that was recorded before changed.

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
the first proof of the file only (test first, `tests/m5/test_m5_proof.py`; for a file with one such proof the
output is the same as before); the comments at the top of `scripts/m5-gpu-run.sh` and `scripts/m5-gpu-verify.sh`.
No guest, no prover and no verifier was changed. The documents that spoke of one proof or one request: `README.md`,
`docs/README.md`, `docs/02-designs.md` (the part "Design 2, proved once" is now "Design 2, proved on a GPU"),
`docs/04-zkvm-choice.md`, `docs/05-open-questions.md`, `docs/06-sources.md`, `docs/FAQ.md`, `docs/explainer.html`,
`crates/README.md`, `tests/README.md`, `plan/ARCHITECTURE.md`, `plan/BUILD-PLAN.md`, `plan/ROADMAP.md`,
`plan/DECISIONS.md`, `plan/BUILD-SESSION-PROMPT.md`, `plan/MASTER-SESSION-PROMPT.md`,
`plan/PUBLIC-RELEASE-CHECKLIST.md` and `research/evidence/sp1-findings.md` (the note at the end of H12). The
entries above are as they were written: where they say "one proof of one request", they speak of the first. The
README's table of what is tracked says that the transcript now has that request's reply of 64 tokens too, in
hexadecimal.

Beside the fault: the checklist counted two places with token ids that GPT-2 wrote, and
`tests/requests/gpt2-512x512.txt` and the transcripts are more; the line now names them.

### Left for the owner

1. **`CLAUDE.md` still says that no proof of GPT-2 124M exists and that part B is to make one.** It was not changed
   in this round either: the file is the owner's, the request came from another agent, and no word of the owner on it
   is in this repository. So (4) of part B stays open, and the milestone's record says so in the places that the
   checklist names. The words proposed, which replace those of the entry on part B:
   - Layout, the bullet "There is a guest program": in place of its last two sentences, "Since milestone M5 there is
     a command that proves mode checked and a verifier. Proved: a run on a synthetic model, on a CPU (part A), and
     GPT-2 124M on the requests of 16 + 16 and 64 + 64 tokens, once each, on a rented GPU machine (part B). The full
     request of 512 + 512 tokens has not been proved."
   - "Proving and crates/verifier", first paragraph: in place of "part B, on the rented GPU machine, is to prove the
     request of 16 + 16 tokens on GPT-2 124M", "part B, on the rented GPU machine on 22 Nov 2026, proved the request
     of 16 + 16 tokens on GPT-2 124M with SP1's CUDA prover, and after it the request of 64 + 64;
     `scripts/m5-gpu-verify.sh` verifies those proofs here".
   - the bullet "A proof is not tracked": add that the proofs of part B are kept outside git.
   - Layout, the bullet on `scripts/`; the bullet "Scripts for the GPU machine"; the bullet "Decisions P-8 and P-9":
     as in the entry on part B.
   When that is settled, three places follow: the status of M5 in `plan/BUILD-PLAN.md`, the result of part B in
   `research/runs/M5-exit-test.md` and the line on `CLAUDE.md` in the repository map of `README.md`.
2. Items 2 to 4 of the entry on part B are open.

## 23 Nov 2026: milestone M5, part B, `CLAUDE.md` corrected with the owner's word

The fourth verification of part B, after fix round 3, failed on one point only, as the three before it had (fix
round 3 made no commit: its agent would not change `CLAUDE.md` at another agent's request): (4) of part B,
"the documents no longer say that no GPT-2 proof exists", was not met in `CLAUDE.md`, and three smaller
sentences elsewhere still spoke of one proof. The build loop allows three fix rounds and then stops, so it
stopped there, and the session asked the owner. The owner approved, in the session, the change of `CLAUDE.md`
and one more round of corrections. Nothing else changed: no program, script, figure or recorded output.

What changed:

- **`CLAUDE.md`, the six places of item 1 of "Left for the owner" in the entry above**, in the words given there:
  the bullet "There is a guest program" (what has been proved: a synthetic model on a CPU at part A, GPT-2 124M on
  16 + 16 and 64 + 64 tokens at part B, not 512 + 512), the first paragraph of "Proving and crates/verifier", the
  bullet "A proof is not tracked", the bullet on `scripts/` (adds `m5-gpu-verify.sh`), the bullet "Scripts for the
  GPU machine" (one long line wrapped too) and the bullet "Decisions P-8 and P-9".
- **The three places that follow from it**: the status of M5 in `plan/BUILD-PLAN.md` (the sentence "Open, for the
  owner" is gone), the result of part B and row (4) of its table in `research/runs/M5-exit-test.md` (all four are
  met), and the line on `CLAUDE.md` in the repository map of `README.md`. In `plan/PUBLIC-RELEASE-CHECKLIST.md`
  the box on this is ticked; the box above it, the owner's approval of the section of `CLAUDE.md` on M5 as a
  whole, is not.
- **Three sentences the third audit named**: `specs/SPEC-0002-checked-matmul.md`, section 1, named only the proof
  of part A and now names the two of part B (status words only; the specification stays Draft);
  `docs/explainer.html`, the box "Guessed", said that one short request was proved on a GPU, and now says two, as
  the note at the top of the same page does; `docs/FAQ.md`, "Why SP1?", the same.

The search, run after the change, finds none of the stale sentences outside this log, which quotes them:

```
$ git grep -nE "No proof of GPT-2 124M exists|is to prove the request|One short request of that model|on a short request, at part B|what it says of proofs is out of date" -- ':!research/log.md'; echo "exit $?"
exit 1
```

### Left for the owner

1. The approval of the section of `CLAUDE.md` on milestone M5 as a whole (`plan/PUBLIC-RELEASE-CHECKLIST.md`).
2. Items 2 to 4 of the entry on part B: whether the proving time may be published in view of the provider's
   clause on benchmarks, P-8 and P-9, and what limits the rate on a GPU machine.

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

### Who did what

- **Decisions P-8 and P-9, and `CLAUDE.md`.** The session that directs the build recorded D-009 (weights and
  hints stay bound by SHA-256) and D-010 (a failed check stays a panic, exit code 1) in `plan/DECISIONS.md`,
  and made every edit of `CLAUDE.md` that M6 needs, in commit `43714f5` on this branch, on the owner's word in
  that session: "go M6"; on P-8 "keep SHA-256"; P-9 left to the session's recommendation, which was to keep
  what is built; "yes, you can edit CLAUDE.md for M6". This session did not change either file's decisions
  or `CLAUDE.md`.
- **A first build agent for M6** stopped without changing anything: the latest message of the owner that it
  saw was a question about the state of the work, and it would not record decisions of the owner, edit
  `CLAUDE.md` or commit on another agent's word. Told why, the owner answered "continue", and this session was
  started.
- **The proof** was made on 23 Nov 2026 by the session that directs the build, on a machine it rented; it
  copied the files off and gave the machine back. This session rented nothing, paid nothing, contacted
  nothing and has no GPU. It read the ten files that were copied off, checked their SHA-256 against those that
  session reported, verified the proof here, made the bundle again from its commit, ran the whole test suite
  in a fresh clone, and wrote the record. No price, no cost and no account is recorded in this repository.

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
   that the session that made the run reported: 915,578,880 bytes, `80571b23...f75f0` (measured here; that
   this file is the one that went to the machine, no log prints).

### Incidents, as the directing session reports them

- A first machine rented that morning never finished loading its container. It was given back with nothing
  run on it.
- The machine of the run was rented from 10:38Z to 13:41Z on 23 Nov 2026. The run ended at about 13:04:26Z (in
  the log), and the machine stayed idle from then until it was given back, because the session's watcher of
  the run missed its end.
- Here: a first form of the check that the text files of the two proofs are in the log, with `grep -F -f`, stopped
  with `grep: out of memory` on the long line of the public values; an `awk` command did it instead (transcript,
  section 1).

### What was built here

- `model/m5_proof.py`: `--m6` reads `research/runs/M6-exit-test.md` with the record of M5 as the starting points
  of the projections, `--bases FILE` does the same for any file, and a new block sets the proof of the full
  request beside what each proof of a smaller request projects for it. Without either option the output is byte
  for byte what section B7 of the M5 record quotes; a new test holds it to that. Tests on made-up input,
  `tests/m5/test_m5_proof.py`, written to fail with the script as it was.
- Comments: the headers of `scripts/m5-gpu-setup.sh`, `m5-gpu-run.sh` and `m5-gpu-verify.sh` say which runs
  of them are recorded; the doc comment of `commitment` in `crates/host/src/lib.rs` says that D-009 settled P-8.
- No program changed: nothing under `crates/guest`, `crates/model`, `crates/claim` or `crates/check`. The
  `PROGRAM` line is the recorded one (transcript, section 6).
- `model/designs.py` was not changed: no measured figure replaces one of its guesses. Its GPU times are
  published rates of other cards applied to measured cycles; the rate measured here is of an L40S, so it stands
  beside them in `docs/01-baseline.md` and `docs/02-designs.md` and replaces none.

### What changed in the documents

- The proof of M6: `README.md` (status, what has been run, set up, tests, reproduce, what is tracked),
  `docs/README.md`, `docs/01-baseline.md` (new section 6), `docs/02-designs.md` ("Design 2, proved on a GPU",
  with what was and was not measured, and the lines that said the full request is not proved),
  `docs/04-zkvm-choice.md` (new "Seen at milestone M6"), `docs/05-open-questions.md` (Q4, the introduction, new
  "What milestone M6 showed"), `docs/06-sources.md`, `docs/FAQ.md`, `docs/explainer.html`, `plan/ARCHITECTURE.md`,
  `plan/BUILD-PLAN.md` (M6 passed), `plan/ROADMAP.md` (phase 3 done; a new item: the serving time of GPT-2),
  `plan/DECISIONS.md` (a note under D-007), `plan/MASTER-SESSION-PROMPT.md`, `plan/BUILD-SESSION-PROMPT.md`,
  `plan/PUBLIC-RELEASE-CHECKLIST.md`, `crates/README.md`, `tests/README.md`, `research/evidence/sp1-findings.md`
  (a note at the end of H12), `specs/SPEC-0002-checked-matmul.md` (section 1).
- P-8 and P-9 are now D-009 and D-010 wherever a current statement called them pending, open or not decided:
  `README.md` (two rows of the table of M3 and M4), `crates/README.md`, `crates/host/src/lib.rs`,
  `docs/02-designs.md`, `docs/04-zkvm-choice.md`, `docs/05-open-questions.md` (Q3, Q24 and the notes),
  `plan/ARCHITECTURE.md`, `plan/BUILD-PLAN.md` (the M4 row), `plan/ROADMAP.md` (two items done),
  `plan/BUILD-SESSION-PROMPT.md`, `plan/MASTER-SESSION-PROMPT.md` (the decisions made),
  `specs/SPEC-0002-checked-matmul.md` (sections 6, 9, 11 and 14; still Draft, still no security claim) and
  `specs/SPEC-0003-integer-gpt2.md` (sections 6 and 12; no integer changed).
- **Left as history, on purpose**: `research/runs/M3-exit-test.md`, `research/runs/M4-exit-test.md` and
  `research/runs/M5-exit-test.md`, records of their day; the entries of this log above this one;
  `model/m3_checked.py`, whose printed line "decision P-8 is pending" the record of M3 quotes byte for byte;
  `crates/check/src/challenge.rs`, whose doc comment calls P-8 pending, because it is guest code and a change
  would change the program; the notes under the pending table of `plan/DECISIONS.md`, kept there as the history
  of P-8 and P-9; and the headings of the dated sections of `docs/05-open-questions.md`, which now say when the
  question was decided.

### Left for the owner

1. **May the proving times be published**, in view of the rental provider's clause on benchmarks (section H13 of
   the SP1 findings)? The one of M6 is in this repository now too, so the answer is due before it goes public
   (`plan/PUBLIC-RELEASE-CHECKLIST.md`).
2. **The serving side of the yardstick for GPT-2 124M.** Measuring it needs a GPU, so a stated cost and a
   go-ahead (`plan/ROADMAP.md`).
3. **What limits the proving rate** on such a machine, and **phase 4 of the roadmap**: a larger model, a
   precompile, or stop. Questions of direction, for the research session.
4. The doc comment of `crates/check/src/challenge.rs` still calls P-8 pending. Correcting it changes the guest
   program, its key and every proof, so it waits for the next change of the guest that is made for another
   reason.
5. The approval of the section of `CLAUDE.md` on milestone M5 (`plan/PUBLIC-RELEASE-CHECKLIST.md`), as before.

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

### Who did what

- The owner asked in the session that directs the build for the serving time to be measured on a GPU,
  averaged over runs, and to be compared with the proving times, and allowed a GPU to be rented after a stated
  cost. That session rented the machine, ran the commands, copied the files off, gave the machine back and, on
  the owner's later word in the same session to store the result in the repository, wrote this record and
  these changes. No build session took part. No price, no cost and no account is recorded here.
- The first attempt stopped before serving anything: pip installed transformers 5.24.0 with vLLM 0.11.0, which
  then fails on GPT-2's tokenizer. The session installed transformers 4.57.6 in its place and ran again; that
  command is not in any copied file, and the record says so. The machine was idle from 17:32Z to 18:03Z between
  the two, because the session's watcher did not see the first attempt stop.

### What was built here

- `scripts/serve-gpt2.py`: the serving script, the same bytes as the `serve.py` that ran. `scripts/serve-gpt2-gpu.sh`:
  the set-up, the pin of transformers and the run in one file; it was not run as one file, and its header lists
  what differs from the three steps that ran.
- `model/serving.py`: reads the serving lines and samples from the record and the proving times from the
  records of M5 and M6 (through `model/m5_proof.py`), and prints b, the multiples, the requests served alone,
  the ratios the documents quote and how busy the GPU was. Tests: `tests/serving/test_serving.py`, on a
  made-up file that says so, on lines it must refuse and on the record; `scripts/test-all.sh` runs both.
- No program changed, and no figure of a proof.

### What changed in the documents

`README.md` (status, the note under the table of Llama 3.1 8B, the row of M6 on serving, a new "Serving GPT-2
124M", the map, reproduce), `docs/01-baseline.md` (section 6), `docs/02-designs.md` (the introduction, "The
multiple for GPT-2 124M", a row in the comparison with the benchmark's provers), `docs/05-open-questions.md`
(the introduction, two lines of "What milestone M6 showed", new "What the serving run showed"), `docs/FAQ.md`,
`docs/README.md`, `docs/explainer.html` (the note), `plan/ARCHITECTURE.md`, `plan/ROADMAP.md` (the item done, a
new one on tuned serving), `plan/MASTER-SESSION-PROMPT.md`, `plan/PUBLIC-RELEASE-CHECKLIST.md`, `CLAUDE.md`
(layout, tests and figures lines), `tests/README.md`. Left as history: the records of M5 and M6 and the
entries of this log above this one, which say that the serving time was not measured.

### Left for the owner

1. **Publishing.** The serving times were measured on a machine from the same rental provider as the proofs,
   so the decision on its clause on benchmarks covers them too (`plan/PUBLIC-RELEASE-CHECKLIST.md`).
2. **Whether to serve again with a tuned set-up**, or on the benchmark's card, before the multiple is quoted
   outside this repository (`plan/ROADMAP.md`). Needs a GPU.

## 24 Nov 2026: the plan of milestones M7 and M8, and decision D-011

The session that directs the build wrote milestones M7 and M8 into `plan/BUILD-PLAN.md` and decision D-011
into `plan/DECISIONS.md`, on the owner's decisions in that session:

- **Design 3 set aside for now.** Asked whether to build the precompile before applying to the benchmark, the
  owner chose to cut the cost of design 2 first. The session's estimate, from the shares measured at M3, was
  that a free inner product would make the full request at most 1.73 times cheaper in cycles and about 1.4
  times in gas (estimate), at the price of a change to SP1.
- **D-011: the digest of the hints by Poseidon2.** SP1 6.10.0 offers guests a Poseidon2 permutation over its
  field KoalaBear, beside SHA-256 and Keccak. Its source was read on 24 Nov 2026: rows per call in
  `sp1-core-executor-6.10.0/src/air.rs`, cost per row in `src/artifacts/rv64im_costs.json`, and the memory each
  call touches in `src/utils.rs`. On those values a Poseidon2 call costs about 192 units per byte hashed,
  Keccak-256 about 565 and SHA-256 about 1,429 (estimate: arithmetic on read values, without the guest code
  around each call). A first figure given to the owner left out the memory term and said 15 units for
  Poseidon2 and that Keccak was dearer than SHA-256; a fact-check of the plan corrected both before it was
  used. The owner chose Poseidon2; M7 measures Keccak beside it.
  The model commitment stays SHA-256, so that it can be checked with `sha256sum`; the condition is a measured
  gain of at least 10 % in gas at M7.
- **Funds.** For M8, only 16 + 16 and 512 + 512 tokens are to be proved, no 64 + 64, and both only if the
  owner's credit covers the stated cost with a margin.

M7 (a cheaper guest in the executor: Poseidon2, the logits digest, the code outside the products) costs
nothing. M8 (the M7 program on a rented GPU, with the CPU and the GPU sampled to find what the proving waits
for) needs a go-ahead with a stated cost. The prompts that start their sessions are in
`plan/BUILD-SESSION-PROMPT.md`. Changed: `plan/BUILD-PLAN.md`, `plan/DECISIONS.md` (D-011, a note under
D-009), `plan/ROADMAP.md`, `plan/BUILD-SESSION-PROMPT.md`, `CLAUDE.md` (two lines on D-011).

## 24 Nov 2026: milestone M7, a cheaper guest, measured in the executor

**M7 passed.** The three changes of the plan, each in its own commit and each measured in SP1's executor on
the requests of 16 + 16 and 512 + 512 tokens with the `PROGRAM` line of the guest that ran: the digest of the
hints by SP1's Poseidon2 precompile (decision D-011), the guest's digest of the logits by the same sponge, and
the code outside the products tuned in five steps without changing an integer. On the full request the program
of M7 takes 18,836,985,890 cycles and 21,618,071,690 PGU, 14.80 % and 31.00 % less than the program of M3 that
M5 and M6 proved (measured; shares derived). Transcript: `research/runs/M7-exit-test.md`. Derived figures:
`python3 -I model/m7_guest.py`. Nothing was proved, and no security claim is made.

### Who did what

One build session, unattended, on the owner's instructions given in advance (`plan/BUILD-SESSION-PROMPT.md`, the
third block of "Prompts for milestones M7 and M8"). Pull request #10 had been merged before the session
started, without its last commit (`9226942`, the owner's go-ahead for M8 in advance); the session carried that
commit onto its branch. No money was spent and nothing was rented for M7.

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
   (measured; record, section 4). Two verifiers that did not build it, each in a fresh clone, passed it at
   `58b4bc1`: one reproduced every cycle and gas figure of the exit test and of change 1 to the last digit, the
   other found nothing wrong in the code, the specification, the tests or the documents (record, section 5).
   Their points worth a word were taken up in one round, which changed no program.

### What was built

- `crates/check/src/challenge.rs`: the sponge of the digest (`digest`, `elements`) and the traits `Sponge` and
  `ValuesDigest`; tag of the seed `intgpt2-check-v2`. `crates/sp1/src/digest.rs`: SP1's permutation natively
  (`sp1_primitives::poseidon2_init`), the vector file `tests/vectors/digests.txt` (`intgpt2-sp1 digests`), and
  Keccak-256 natively for the variant. The guest: the precompile behind `Sponge`, the digest written on its
  standard error, the variant `hints-keccak` (off in the recorded program).
- The native commands `check`, `tamper` and `sweep` moved from `intgpt2` to `intgpt2-sp1`, because the top-level
  workspace cannot compute the digest without SP1; `crates/host` takes it as a `ValuesDigest`.
- The Python oracle reads the digests from `tests/vectors/digests.txt` instead of computing Poseidon2; the fixtures
  of the hints carry the digest their seed is derived from.
- `crates/model`: `prim::attention_row`, `prim::quantise_with_max`, `prim::layer_norm` returning its largest
  magnitude, the queries, keys and values over slices, the residual add over slices, and the arg-max keeping its
  largest entry, each with a test that it gives the integers it gave.
- `scripts/m7-runs.sh`, `scripts/m7-keccak.sh`, `scripts/m7-exit-test.sh` (step 16 of `scripts/test-all.sh`),
  `model/m7_guest.py`; the exit tests of M4 and M5 and `model/m4_tamper.py --control` point at the recorded
  program instead of the record of M3.
- New program: 202,456 bytes, SHA-256 `c6460347...4a5c`; its key is in `crates/verifier/program.txt`.

### What changed in the documents

`specs/SPEC-0002-checked-matmul.md` (sections 6, 8, 9, 11, 13 and 14; still Draft, no security claim),
`specs/SPEC-0001-claim.md` (section 8, what the digest of the logits is), `specs/SPEC-0003-integer-gpt2.md`
(section 6: the commitment stays SHA-256; no integer changed), `plan/DECISIONS.md` (D-011 measured),
`plan/BUILD-PLAN.md` (M7 passed), `plan/ROADMAP.md`, `plan/ARCHITECTURE.md`, `plan/BUILD-SESSION-PROMPT.md`,
`plan/MASTER-SESSION-PROMPT.md`, `docs/02-designs.md` ("Design 2, made cheaper"), `docs/05-open-questions.md`
("What milestone M7 showed"), `README.md` (status, "Milestone M7", the map, the tests), `crates/README.md`,
`tests/README.md`, `research/evidence/sp1-findings.md` (section H14, what was read in SP1's source), and
`CLAUDE.md` (its own commit, for the owner's approval). Left as history: the records of M3 to M6 and the
entries above this one; `model/m3_checked.py` and `model/m4_tamper.py`, whose output on the records of M3 and
M4 is unchanged.

### Left for the owner

1. **The edits of `CLAUDE.md`.** They describe what M7 built (the commands that moved, the digest, the new
   section on M7). The rule that SHA-256 is called in one module, `crates/check/src/challenge.rs`, stands as it
   was; beside it the file now says that the sponge of the digest of the hints is defined in that module and
   that its permutation is called, as the plan of M7 has it, in the guest and in `crates/sp1`. If the owner read
   the old sentence as covering every hash of the check, that is a change of a rule and needs the owner's
   word; the pull request asks for it.
2. **What comes after M8**, given that the code outside the products is 36.63 % of the cycles of the full
   request in the program of M7 (derived, `python3 -I model/m7_guest.py`): a change of method there, or design 3
   (`plan/ROADMAP.md`, phase 4).

## 24 Nov 2026: milestone M8, the program of M7 on a GPU

**M8 passed.** On a rented GPU machine with one NVIDIA L40S and the same hardware as at M5 and M6, SP1's CUDA
prover made one compressed proof each of the checked guest of M7 on GPT-2 124M: 16 + 16 tokens in 893.255 s of
proving and the full request of 512 + 512 tokens in 4673.533 s (measured). Both were verified on the laptop against
the key of M7, and the ten changed cases were refused for each. Against the proofs of the program of M3 that is
0.852 and 0.735 times the proving time, and the multiples of serving cost became 2.14 x 10^6 and 1.51 x 10^5
(derived). Transcript: `research/runs/M8-exit-test.md`. Derived figures: `python3 -I model/m5_proof.py --m8` and
`python3 -I model/serving.py --proofs research/runs/M8-exit-test.md`. No security claim is made.

### Who did what

The session that built M7, unattended, right after M7 passed, on the owner's go-ahead given in advance
(`plan/BUILD-SESSION-PROMPT.md`, the third block of "Prompts for milestones M7 and M8"; `plan/BUILD-PLAN.md`, M8).
It made the laptop changes, the bundle and a cost statement, applied the plan's rule on funds, which allowed both
proofs, rented the machine, ran the set-up and the two runs, copied the files off and checked them, gave the
machine back, verified the proofs here, wrote the record and had it checked by two verifiers. The estimate, the
price and the funds are in the session's report to the owner, not in a tracked file.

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

- Copying the bundle of 931,624,960 bytes from the laptop to the machine went from 01:17:59Z to 01:42:17Z, longer
  than the set-up after it, which had ended by 01:46:41Z. The machine was rented from 01:16:28Z to 03:25:38Z.
- A command of the session that was to end its loop of readings on the machine used `pkill -f`, which matched the
  command's own shell, so it ended before it did anything: the case that the plan's "Rental safety" warns of. It
  was run again without it; the files were then copied off and checked. The proof's line `end` is at 03:22:49Z,
  the session's watcher, which looked every 30 seconds, saw the run's last line at 03:23:23Z, and the machine was
  given back at 03:25:38Z.
- The bundle was made at `da059e4`, then the head of this branch, and not at the head commit of M7's pull request,
  `bf2d846`, as the plan words it: the CPU columns that this exit test asks for are in `scripts/m5-gpu-run.sh`,
  which the bundle carries, and came with `da059e4`. No file under `crates/` differs between the two commits, and
  the machine checked the guest's file and computed its key (record, "What the files do not show").

### What was built here

- `scripts/m5-gpu-run.sh`: three CPU columns in the samples, of the machine from `/proc/stat` and of SP1's GPU
  server and the proving command from `/proc/PID/stat`, and a line `CPU` per proof; tests on made-up `/proc`
  files in `tests/m5/test_scripts.py`.
- `model/m5_proof.py`: the counts of a proof by the program of its key; `--against` and `--m8`, SP1's lines with
  the seconds between them, and the container's throttling; tests in `tests/m5/test_m5_proof.py` on
  `tests/m5/made-up-gpu-run-m8.txt`, which says in its first line that it is made up. The outputs that the records
  of M5 and M6 quote do not change.
- `model/serving.py --proofs`: the multiples of the proofs of a given record; tests in
  `tests/serving/test_serving.py`.

### Not done

- Nothing was tried to make the GPU wait less: not part of M8.
- The proof of 64 + 64 tokens was not made again; the plan has no 64 + 64 for M8.
- The whole suite was not run for the record; the quick suite and the exit test of part A of M5 were (record,
  section 10).

## 24 Nov 2026: the README made a short overview; its tables moved to RESULTS.md and BUILDING.md

On the owner's request, `README.md` became a short overview for a reader new to the project: why it exists, the
idea, what was achieved, how the pieces would fit in a data centre, and what is still pending, with links to
the rest. Nothing was measured or derived for it; every figure it quotes is one of the records or of a script
under `model/`, with its grade. The long sections it held were moved unchanged: the status paragraph, "What is
known so far" and "What has been run" to `RESULTS.md`; the repository map, "Set up" (with "Set up, M5" and the
table of what is tracked), "Run the tests" and "Reproduce the numbers" to `BUILDING.md`. "How numbers are
graded", "Credit" and "Licence" stay in the README. Records written before this entry that cite `README.md`,
"Set up", or "What has been run", mean those sections in their new files; both files say so at the top.
Changed beside them: `CLAUDE.md` (Layout: what the three files hold), `plan/PUBLIC-RELEASE-CHECKLIST.md` (the
proofs of M8 and the multiple since M8 in the item on the README; where the table of what is tracked now is),
and the message of `model/guest_loops.py` that points at "Set up". The section of the README on a data centre
describes how the built prover and verifier would be used; the queue, the delivery of proofs and serving the
integer model are not built, and it says so.

## 24 Nov 2026: what design 1 would take to prove the full request, projected

The owner asked what the first idea, design 1 (the forward pass as ordinary code, no check), would cost against
what is proved now. `model/serving.py --design1` projects it from the records, nothing typed in: the 8.599 x 10^11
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

### Who did what

The session that built M7 and M8, after M8 was merged, on the owner's go-ahead of the same day for this proof; the
plan of M7 and M8 had left out 64 + 64 tokens for lack of funds. It measured the request in SP1's executor, made the
bundle, rented the machine, ran the set-up and the run, copied the files off and checked them, gave the machine
back, verified the proof here, wrote the record and had it checked by two verifiers. The estimate, the price and the
funds are in the session's report to the owner, not in a tracked file.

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

### Incidents

- Copying the bundle of 198,604,800 bytes from the laptop to the machine went from 07:47:52Z to 07:57:54Z. The
  machine was rented from 07:46:37Z to 08:26:13Z.

### What was built here

- `tests/requests/gpt2-64x64.txt`, the request that milestone M5 proved, now tracked; `scripts/m7-runs.sh` accepts
  `64x64`; the verifier's test of the tracked requests reads it too.
- `RESULTS.md` has a section on this proof after that of M8, and the table of milestones of `README.md` a row.
- `model/m5_proof.py` takes the cycles and the gas of the program of M7 on 64 + 64 tokens from the record of this
  proof (its section 3) and names that record in its first line; tests in `tests/m5/test_m5_proof.py`, among them
  one that holds section 8 of the record of M8 to what `--m8` prints. The outputs that the records of M5 and M6 quote
  do not change. That of M8 has one more line, the projection of 64 + 64 tokens from the proof of 16 + 16, which its
  section 8 now has, with a note.

### Not done

- Nothing was tried to make the GPU wait less.
- The whole suite was not run for the record; the quick suite was (record, section 11).

## 25 Nov 2026: the plan of milestone M9, feed the GPU

Planned by the session that directs the build, on the owner's decisions of 24 and 25 Nov 2026: after M8 the
three things to try are, in this order, a better machine, the GPU's fully idle time (0 % in 24.3 % of the samples
of the full request at M8) and its average utilisation (46.4 %). The bounds, derived from those samples: at most
1.32 times faster if only the fully idle time went, at most 2.16 times if the GPU were busy all the time. M9 first
reads SP1's GPU server in its source, which is in SP1's repository under `sp1-gpu/` and not, as `CLAUDE.md` says,
nowhere to be read; then proves 16 + 16 tokens under several configurations of machine, CPU count and settings,
and the full request once with the best. It changes no program. The rental stays with the provider of M5 to M8;
at most US$10 for all of M9. Plan: `plan/BUILD-PLAN.md`, "Milestone
M9"; prompt: `plan/BUILD-SESSION-PROMPT.md`, "Prompt for milestone M9".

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

### Who did what

One session, unattended, on the owner's go-ahead given in advance (at most US$10 for all of M9 and at most three
rentals; `plan/BUILD-PLAN.md`, M9): it read the server, wrote the scripts with their tests and the bundle, rented two
machines, ran `scripts/m9-gpu-runs.sh` on each, copied the files off and checked them, gave the machines back, verified
the proofs here, wrote the record and had it checked by two verifiers. The estimate, the price and the money spent are
in the session's report to the owner, not in a tracked file.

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

- The laptop's stable Rust toolchain became 1.100.0, from 1.99.0: a command of the session ran `rustc` inside the clone
  of SP1, whose `rust-toolchain.toml` names the channel `stable`, and rustup updated it. The repository needs Rust
  1.91.1 or newer and pins none; the machines kept 1.99.0 (`scripts/m5-gpu-setup.sh`). Nothing in the clone was built.
- Copying from machine 1 to the laptop ran at about 20 to 35 kB/s per stream; the files of each run were copied while the
  next ran, the outputs of the proofs compressed with `xz` on the machine first, so that the machine stood idle only for
  the last copy.
- A command of the session ran `model/m5_proof.py --permits` once on machine 2, at the lowest priority, on the partial
  output of its proof while it was being made, to look at the permit's times; nothing from it is used.

### What was built here

- `scripts/m5-gpu-run.sh`: `--label`, `--env NAME=VALUE`, `--cpus N`, `--skip-smallest`; the container's CPU time and
  throttling and the time in each sample; the lines `RUN`, `AFFINITY`, `SERVER-ENV` and `CONTAINER`; the lines at level
  debug kept out of the log. `scripts/m9-gpu-runs.sh`: the runs of M9 one after another, the hints of the full request
  made on the machine and held to the record of M7, the plan's rule for the full request and its stop rules. Tests in
  `tests/m5/test_scripts.py`.
- `model/m5_proof.py`: the table of every proof with the configuration of its run, `--beside`, `--m9` and `--permits`;
  `model/serving.py --proofs` takes a record with several proofs of one request. Tests on made-up files that say so.
- `research/evidence/sp1-findings.md`, section H15; `CLAUDE.md` corrected where it said the server's source could not be
  read (its own commit, for the owner's approval).

### Not done

- The patch that H15 suggests (taking the permit only once a shard's traces are ready) is written down, not made: no
  change to SP1.
- Machine 2 made R1 only, as the plan asks; the settings of R4 and R5 were not tried on it.
- The whole suite was not run for the record; the quick suite was (record, section 11).

## 26 Nov 2026: milestones M10 and M11 planned

By the session that directs the build, on the owner's decisions of that day (`plan/DECISIONS.md`, D-012 to D-015):

- Before going public, a second architecture: SmolLM2-135M of the Llama family (proposed; its facts asserted and
  to be checked at part A), proved with the same SP1, check and verifier code as GPT-2 124M, GPT-2's program and
  key unchanged; at most US$10 of rental (`plan/BUILD-PLAN.md`, "Milestone M10").
- Then going public, in a new session: the whole repository reviewed again, the README by four stages with their
  results and animated figures, a roadmap, guides for integrators, builders and model authors, licence MIT OR
  Apache-2.0, no rental provider named and no dollar figure from a provider's prices ("Milestone M11").
- Prompts: `plan/BUILD-SESSION-PROMPT.md`, "Prompts for milestones M10 and M11".

## 26 Nov 2026: the model of M10 is Gemma 3 270M

The owner chose Gemma 3 270M (`google/gemma-3-270m`) for milestone M10, for visibility, over SmolLM2-135M, which the
plan first proposed (a plan for Llama 3.2 1B, pull request #19, was closed unmerged). Its design differs from GPT-2's
more than a Llama model's would: sliding-window attention in five layers of six, one key-value head, four RMSNorms per
layer and on queries and keys, two rotary bases, GeGLU, a vocabulary of 262,144 (all asserted, to be read from its
files at part A). Its terms of use are gated on Hugging Face: the owner accepts them and logs in on the laptop before
the session. The stop rule on cycles is now four times GPT-2's program of M7; the cap stays US$10
(`plan/BUILD-PLAN.md`, "Milestone M10"; `plan/DECISIONS.md`, D-015).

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
   (measured; derived). On the short request 87.8 % of the cycles are paid once whatever the request's length (hashing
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
8. **The model's files.** Google's repository hands them out behind a form that was not approved in time. On the
   owner's decision they came from a copy without a form and were held to the hashes that Hugging Face publishes for
   Google's repository (`research/evidence/gemma3-findings.md`). `scripts/m10-setup.sh` does that anonymously.

### How part B went

The machine proved both requests by itself in under two hours. Getting the files off it took until the next morning.
The laptop went to sleep for eight hours while the full request was being proved; the machine finished, stood idle and
was stopped by the timer the session had set on it, with its disk kept, and could not be started again while its card
was in use. Two other machines were rented and given back unused: the route to both lost 10 to 25 % of the packets.
The first machine started again that night; the proof of the full request was on its disk, was copied off and verified,
and the serving run was made. Then the laptop lost its network, a script of the session reported the machine given
back when it was not, and the machine stood idle until its timer stopped it once more; the serving run's files were
copied off the next morning in two minutes, and the machine given back.

### Incidents and lessons

- A run of hours must not depend on the laptop staying awake and connected: either the machine does every step by
  itself and its results stay reachable, or the laptop is kept awake by arrangement. A machine that stops itself keeps
  its disk and may not start again for a long time.
- A script that gives a machine back must check that it is gone, and must not take a failed query for a yes.
- The route to a machine should be tried with a small file before anything depends on it.
- The first run of the exit test printed two paths of the laptop; corrected, and run again (the record, section 2).
- The session's first download of the model was not made by `scripts/m10-setup.sh`; the script's own download was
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

The session that directs the build read M10's report and its record after pull request #21 was merged, and checked
the merged change: GPT-2's program, `crates/verifier/src`, `crates/guest`, `crates/claim` and SPEC-0001 to SPEC-0003
are unchanged; `crates/check` and `crates/model` gained 207 lines and lost none; no tracked file names the rental
provider, a host or a price; no file of the model is tracked (the largest new files are the synthetic fixtures, at
most 170,760 bytes).

`plan/BUILD-PLAN.md` gains the subsection "What M10 changed for M11": the claim stated with M10's finding on the
check, both architectures in Stage 2's results, the notice of the Gemma terms, Google's repository as the first
source of the model's files with the copy as the fallback, a note on symbolic links for Windows, what
ADDING-A-MODEL.md is written from, and two items of the roadmap. The working rules gain one for runs of hours on a
rented machine, from M10's incidents. `plan/ROADMAP.md` gains the two items; the M11 prompt in
`plan/BUILD-SESSION-PROMPT.md` checks for this update and reads the Gemma findings.

The same day, the owner's further requests went into M11's plan (`plan/BUILD-PLAN.md`): the README's look and voice,
chosen after the READMEs of fifteen projects were read (subsection "The README's look and voice"); both models'
proofs published as assets of a release (`plan/DECISIONS.md`, D-016); and the roadmap by stage, with rules that keep
it updatable (subsection "The roadmap by stage, made to be updated"). In that roadmap, Stage 3 is the inner-product
precompile and better compatibility with different models, and Stage 4 is a tensor unit with matrix multiplication
over weights in committed memory outside the VM.

## 27 Nov 2026: milestone M11, going public

One session that had not built the repository, on the prompt of `plan/BUILD-SESSION-PROMPT.md`, "M11: going
public". Nothing was rented and nothing was proved. The record is `research/runs/M11-exit-test.md`; the checklist,
with how each box was checked, is `plan/PUBLIC-RELEASE-CHECKLIST.md`.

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
first clone, lost to a restart of the laptop, the session had read 46.14 s, 0.38 s and 0.73 s.

### What was found

- **The two set-up scripts did not commute.** Run after `scripts/m10-setup.sh`, `scripts/m1-setup.sh` removed
  SentencePiece from the Python environment, and one test of the second architecture then failed inside the exit
  test of M1. A fault of M10, where the whole suite was not run; found in the first fresh clone;
  `scripts/m1-setup.sh` now leaves the package in place.
- **Searches that could not fail.** The session's first searches for dollar figures and internet addresses used a
  pattern that this git reads otherwise, and matched nothing whatever the files held. They were made again by a
  script that reads the files itself (the record, section 8).
- **Google's repository still refused** this project on 27 Nov 2026, so of the first source of Gemma's files only
  the refusal, a wrong file and the fallback were tried.
- **The history holds what the files no longer do**: the provider's name and the rental index in the tree of 176
  commits. Listed in the record and in the pull request; nothing rewritten.

### The owner's word at the end of the session

The release `v0.1.0` and the switch to public wait until the open items of stage 2 are done
(`plan/ROADMAP.md`); the pull request of M11 makes neither. The README's section on checking a real proof stays
as it is until then. Three of those items change both guest programs, so the release will need new proofs.

### Not done

- A download from Google's repository that succeeds.
- The figures looked at on GitHub's own pages, in both themes: for the owner.
- Anything on the repository itself: its visibility, description, topics, the release and its tag are the owner's.

### The verifiers, and the rounds of fixes

Two verifier agents that had not written the changes read the branch as strangers, each in a clone of its own,
in rounds (the record, section 10). Round 1, at `fdf1777`: one found no wrong number and 12 other things, two of
them serious (the first figure drew the guest program as fixed, and the README's first sentence claimed more than
a proof gives); the other found 14, three serious (the history, sentences that still described the rental
provider too closely, and `scripts/m10-setup.sh`, whose one command to Google's repository ran under the offline
setting of every script and could never have succeeded). Fixed in commit `b6036af`. Round 2, at `20558fb`: 4 and
10 findings, one serious (more sentences of the same kind, two of them written by the fix); among them five
places in `docs/03-prior-art.md`, `docs/04-zkvm-choice.md` and `docs/01-baseline.md` where a statement about
another project lacked a source or a grade, found by a reading of about 145 such statements that the first round
had left out. Fixed in the commit after it (`7d09432`). Round 3, at that commit: the fixes confirmed, and four
small findings (a search of the record that counted its own line, one more sentence of this log, a sentence of
the record that went beyond a verifier's question, and a line of `docs/04-zkvm-choice.md` on Jolt), corrected in
the last commit of the branch. Three rounds of fixes, as many as the plan allows.

## 28 Nov 2026: milestone M12 planned, Stage 2 complete before going public

The owner decided that Stage 2 is finished before the release and before the repository goes public (`plan/
DECISIONS.md`, D-017). The session that directs the build wrote milestone M12 (`plan/BUILD-PLAN.md`) and its prompt
(`plan/BUILD-SESSION-PROMPT.md`). M12 has four items: the GPU server's permit (H15), several requests in one proof,
the order of the check's pass over a weight matrix (H16), and a control on the machine of the proofs. They are done on both architectures, with part A on the laptop ($0) and part B on one rented
machine (at most US$10). D-017 amends D-016: the release `v0.1.0` comes after M12 and carries M12's proofs. Poseidon2 for the model
commitment was considered and left out: once requests are batched it would save about one or two percent of a full
request (estimate), and `sha256sum` keeps the commitment checkable with a standard tool, so D-011 holds.

The planning session's estimates, to be replaced by M12's measurements:
- on the full request, about 1.1 to 1.5 times faster for GPT-2 and 1.2 to 1.8 times for Gemma;
- on short requests in batches of eight, about 3 to 5 times cheaper per request;
- the multiple stays near 10^4 to 10^5 on the full request.

The plan was written on its own branch, beside M11's pull request, and is rebased onto `main` after M11 is merged.
The milestone tables and `plan/ROADMAP.md` gain M12 at that point, because M11 rewrites them.

## 28 Nov 2026: milestone M12, part A: the pass in blocks, several requests in one proof; part B not started

One build session, on the prompt of `plan/BUILD-SESSION-PROMPT.md`, "M12: Stage 2 complete", on the branch
`m12-stage2-2026-11-28` from commit `69d6616`, the last of `main` before M12. The record is
`research/runs/M12-exit-test.md`. Part A, on the laptop, is done. Part B, on a rented machine, was not started:
the session's command to rent was refused by the permission layer of the tool the session runs in, which the
session did not work around. Nothing was rented and nothing was spent. Everything part B needs is written and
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
fire. The planning session's lower bounds for the part paid once, 2.68 x 10^9 and 6.13 x 10^9 cycles, were of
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
- **`plan/BUILD-SESSION-PROMPT.md` named the rental provider's command line**, in the prompt of M12, against
  D-014. Reworded in this branch.

### Open, for the owner

- **Part B was not started.** The prompt gave the go-ahead for the rentals in advance; the tool the session
  runs in refused the command that rents, and the session stopped there, as the prompt's rule for a decision
  that is the owner's says. What is ready: the bundle is made by `scripts/m12-bundle.sh --baseline FOLDER`, and
  the machine runs `m12-gpu-all.sh`. The list is estimated at 6.3 machine-hours, 8.2 with a margin of 30 %
  (`python3 -I model/m12_stage2.py`, projected and estimated). Items 1 and 4, the proofs of the new programs,
  the batch proved, the serving runs, the release's files and the two verifier agents all wait for it.
- **The benchmark and batches.** Whether one proof file may be released for several requests of a session is
  not said in the documents read (`research/evidence/benchmark-batching.md`, rows 4 and 7). It matters only to an
  adapter, which this repository does not have.
- **The README's "Check a real proof yourself"** still names the proofs of M9 and M10, which the verifiers of
  this branch refuse for their program; they verify at commit `69d6616`. It is rewritten with part B, when M12's
  proofs exist.

### Not done

- Everything of part B: the patched server built and measured, the control, the proofs of the new programs, the
  batch of eight proved, two full requests of Gemma 3 270M in the executor, the serving runs.
- The release `v0.1.0` prepared with M12's proofs; the two verifier agents; the pull request.
- The whole suite (`scripts/test-all.sh` without `--quick`): the quick suite was run.


## 28 Nov 2026: milestone M12, part B: both models on one rented machine; the release's proofs

Part B of `plan/BUILD-PLAN.md`, "Milestone M12", on the branch of part A. The record is
`research/runs/M12-exit-test.md`; the derived figures are `python3 -I model/m12_stage2.py --proofs`. No security
claim. Gemma 3 270M is Google's model, released under the Gemma Terms of Use (https://ai.google.dev/gemma/terms).

### What was done

- **The rental.** The session's first command to rent had been refused by the permission layer of the tool it
  runs in (the entry above). The owner then gave the go-ahead in the session, and one machine with one NVIDIA
  L40S was rented, once. The laptop started `scripts/m12-gpu-all.sh` there from the bundle of commit `6a1b4f7`,
  copied the machine's archive after every step, and gave the machine back when the last archive was here; the
  rental tool's listing then showed no instance. The script ran 24,438 s, 6.79 hours, against the 6.3
  machine-hours of the cost statement. Nothing of the rental is in a tracked file.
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

- `scripts/m12-verify.sh` (new): every proof of the machine's archive verified here. `scripts/m5-gpu-verify.sh`:
  its changed copies follow the claim of M12, and a proof file with one bit changed may be refused as a file
  that does not decode.
- `model/m12_proofs.py` (new; `model/m12_stage2.py --proofs`): the figures of part B from the record, with the
  shards of the earlier proofs from the record of M10 and the serving runs of the records. Tests:
  `tests/m5/test_m12_proofs.py` on a made-up record that says so.
- `model/public.py`: the newest proof of each model is that of M12, with its own serving run; the times of
  `scripts/verify-release.sh` come from the record of M12; the control, the two servers and the batches are
  figures the README must state. `model/figures.py`: the stages figure shows every proof of both models.
- `scripts/m12-exit-test.sh`, step 6, reads the proofs of M9 and M10 from `out/m12/earlier-proofs`, since
  `out/release-v0.1.0` holds the proofs of M12.
- Documents a result contradicted: `ADDING-A-MODEL.md` ("it is on the roadmap and not done", of the pass),
  `research/evidence/sp1-findings.md` (H15: the patch "written down and not made"; H16: "nothing was
  measured"), the README's "changes nothing in it" about SP1, and the README's roadmap.

### Open, for the owner

- **Which proofs lead the README**: the newest, which are the release's, or the fastest (M9's for GPT-2 124M).
  The README now leads with the newest and names the fastest beside them.
- **The release's proofs are patched-server proofs.** If the release should hold proofs made with SP1's
  released server, both full requests must be proved again: a stated cost and a go-ahead first.
- **Why the machine proved more slowly is not established.** Its quota of 30.72 CPUs was under the 32 the plan
  asked for (the script read 30.72 once it ran), and lies between M9's 40.96 and M10's
  30.60; the quota held its processes back in far more periods than on those machines. On the roadmap as
  "later": find out which property of a machine matters before the next rental.
- The points of part A stand: item 3 is two rows a step, more than a reordering; a batch's requests share the
  attention checks' challenge vectors; whether the benchmark counts a proof of several requests.
- Found by the two verifier agents and listed in the record: the seed's tag and message changed for every
  request, a single one too, although the plan lists the derivation of the challenges under what must not
  change; whoever verifies one request of a batch needs every request of it; seven commits hold the rental
  tool's name in the prompt of M12.

### Not done

- The full request with the released server or with the programs before M12 on this machine; a batch of full
  requests as a proof; a second proof of anything.
- The whole suite (`scripts/test-all.sh` without `--quick`): the quick suite was run.

## 28 Nov 2026: M12, after the exit test: both full requests again, SP1's released GPU server, a faster machine

Asked for by the owner in the build session, after part B: the machine of part B was slower than those of M9
and M10, and its full requests were made with the patched GPU server. The record is
`research/runs/M12-full-requests.md`; the derived figures are
`python3 -I model/m12_stage2.py --proofs research/runs/M12-full-requests.md`. No security claim.

### Done

- `scripts/m12-gpu-all.sh` got options: `--released-only`, `--skip-batch`, `--skip-executor`,
  `--skip-new-short`, `--min-cpus N` (stop if the container's quota is smaller) and `--gate-control S` (prove
  the control of GPT-2 124M first, and stop if it took more than S seconds). Tried in a container on the
  laptop before a machine was rented.
- **Machine 2** (a quota of 53.76 CPUs): the control of GPT-2 124M in 448.967 s, 1.052 times M9's 426.886 s,
  over the gate of 440 s that the session had set; the script stopped and the machine was given back.
- **Machine 3** (a quota of 40.96 CPUs): the control in 423.634 s (GPT-2 124M) and 1,278.247 s (Gemma 3 270M),
  0.992 and 0.921 times the times of M9 and M10; the full requests with the programs of M12 and SP1's released
  GPU server in 2,466.357 s and 4,340.115 s (measured, one proof each); both models served on it.
- Every proof of a real model of both machines verified on the laptop: machine 2's one proof with 11 changed
  cases refused, machine 3's four with 42 (`scripts/m12-verify.sh`).
- The release's two files are machine 3's proofs of the full request; `scripts/verify-release.sh` in a fresh
  clone took 39.51 s.
- `model/m12_proofs.py` reads a record of several machines, each under a heading `## Machine N: `;
  `model/public.py` reads the later record, and its `headline` is the lowest multiple of each model
  (`plan/DECISIONS.md`, D-018, the owner's decision of this day); `model/figures.py` fills that mark.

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

### Decided by the owner

- The README leads with the lowest multiple of each model: 8.02 x 10^4 (GPT-2 124M, M9) and 1.11 x 10^5
  (Gemma 3 270M, machine 3), with no note on GPT-2 124M's row under the first table; the notes are under the
  table of every proof and in `RESULTS.md`. D-018. The release carries the newest proof of each model, made with SP1 as
  released.
- Three machines were rented for M12 where the plan allowed two: the second and third on the owner's go-ahead
  in the session.

### Not done

- The programs of M12 on 16 + 16 tokens, a batch, or the patched server on machine 3; the full request on
  machine 2; a second proof of anything.
- Why one rented machine proves faster than another: not established; on the roadmap.

## 29 Nov 2026: milestone M13 planned, the costing of Stage 3's precompile

M12 was merged on 28 Nov 2026 (pull request #25). The owner made Stage 3 next, starting with its costing
(`plan/DECISIONS.md`, D-019). The session that directs the build wrote milestone M13 (`plan/BUILD-PLAN.md`) and its
prompt (`plan/BUILD-SESSION-PROMPT.md`). M13 reads SP1's precompile path and records it (H17), measures the check's
sums through SP1's existing 256-bit multiply-add in the executor (a variant behind a feature, never the recorded
program), projects a dedicated inner-product table with a script, and lists what a fork of SP1 takes. It needs no GPU
and no money and changes neither guest program, so the release `v0.1.0` is not affected; whether the release and going
public wait for M13 is pending (P-10).

Read by the planning session in SP1's source on 29 Nov 2026, for M13 to check (file and line in the plan):
- SP1's GPU prover builds a table that has no GPU trace generator on the CPU, and interprets every table's constraints
  with generic kernels, so a new table needs no CUDA;
- a new table changes the map of recursion keys, which is built from the core machine's shape, and the root of that
  map, which `sp1-verifier` hard-codes, so a fork includes the verifier.

The planning session's estimates, to be replaced by M13's figures:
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
  `RESULTS.md`, `docs/05-open-questions.md`, `crates/README.md`, `BUILDING.md`, `CLAUDE.md`; the question for the owner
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
  run's 1.150 and 1.273. The planning session's ceiling of about 2 was in cycles, and its 1.3 to 1.7 gave no unit. Of the
  variant's change in gas the method explains 50 % and 38 % on the full requests; if a table paid the rest as well,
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
  instructions a term where 11 suffice; the session stopped it and ran everything again. A variant that stands in for
  an operation must be read in its disassembly before it is measured.
- `tests/m5/test_scripts.py`: two tests of the memory guard failed on this machine after passing at the baseline the
  same night, because macOS compressed the test's 1,200 MiB of one repeated byte below the 1 GiB limit. The test's
  child now writes random bytes.
- In zsh a variable that holds two words is one argument; loops over such lists were run under `bash -c`.

### Open, for the owner

- **P-11**: build the table in a fork of SP1, or not (the figures are in the record, "The question for the owner").
  Settled the same day, below.
- **P-10**: when to make the release; M13 changed no program, so the release's files are as M12 left them.

## 29 Nov 2026: no inner-product table for now (D-020)

- **The owner settled P-11 with option (b), not now**, after M13's figures: no fork of SP1 is built for Stage 3's
  table; the variant and the projection stay (`plan/DECISIONS.md`, D-020).
- **The README states the projection's best case only**, by the owner's choice: 1.46 and 1.38 times less prover gas,
  6.38 x 10^4 and 8.05 x 10^4 times serving (projected, the best case, with its assumptions). `model/public.py`
  prints and checks those lines and `model/figures.py` draws a mark at each instead of the range; the range stays in
  `RESULTS.md`, `plan/ROADMAP.md`, `docs/02-designs.md` and the record. The roadmap moves the table to later.
- P-10, when to make the release, stays the owner's.

## 29 Nov 2026: the README polished before going public (D-021, D-022)

A polish session on the owner's instructions, one change at a time; nothing measured, proved or rented.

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
