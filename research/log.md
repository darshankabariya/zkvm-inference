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
11. For GPT-2 124M, design 2 is estimated at 6 to 55 GPU-minutes per reply depending on the zkVM, under a
    dollar at current rental prices. Compute is not the obstacle; engineering is.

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
