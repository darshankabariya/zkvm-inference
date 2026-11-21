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
