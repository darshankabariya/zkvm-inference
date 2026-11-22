# 04. Which zkVM first, and why SP1

Written 21 Nov 2026, updated the same day after milestone M0 and on 22 Nov 2026 after milestone M2. The
comparison is a reasoned choice, not a measurement: every fact in the table is taken from `01-baseline.md`
section 3 and the evidence files, and the judgement is ours. What M0 then checked on SP1 itself is in
"Confirmed at milestone M0" below, and what the first long run showed in "Seen at milestone M2".

## Short answer

SP1 is the first zkVM (`plan/DECISIONS.md`, D-007). It was chosen because it has the least friction for
design 2, not because it is the fastest. It is the only one of the six that is 64-bit, can address a whole
model, has no stated limit on the length of one execution, publishes its own cost model, and has a CUDA
prover. Milestone M0 read the licence of its GPU prover and ran its executor on the development machine;
neither turned up a reason to switch. Milestone M2 ran the whole integer GPT-2 as ordinary code in that
executor, 2.4 x 10^10 cycles in one execution, and did not either. No proof has been generated yet.

## What design 2 needs from a zkVM

| Need | Why it matters for design 2 |
|---|---|
| 64-bit registers | The check multiplies by random numbers in a 61-bit field. On a 64-bit machine that is a few instructions per product; on a 32-bit machine several times more. |
| Enough guest memory | GPT-2's integer weights file is 128.1 MB (128,057,104 bytes, measured at milestone M1), and every matmul result arrives as a hint. Larger models need far more. |
| A long single execution | Design 2 on GPT-2 is estimated at 1.3 x 10^10 to 2.6 x 10^10 cycles for one reply. |
| Cost visible without a GPU | The first five milestones measure cycles on a laptop. A published cost model turns cycles into expected proving cost. |
| A GPU prover | The yardstick is GPU time. |
| An accelerated hash | The guest hashes the weights and all hints. |

## The six, against those needs

| | Registers | Guest memory | Length of one execution | Cost model published | GPU prover | Published speed, cycles/s per GPU |
|---|---|---|---|---|---|---|
| **SP1 6.x** | 64-bit | 48-bit addresses; holds 8 GB by address space | shards chain; no cap found (its hosted network caps a request at 10^12 gas) | yes: columns and constraints per instruction, "prover gas" | yes, CUDA | 7.8 M (self-reported) |
| ZisK 1.4 | 64-bit | RAM 512 MB, input under 2 GB | 2^36 steps (6.9 x 10^10) | yes: cost units per operation | yes | 6.7 M (self-reported); 3.6 M measured by a third party on an older version |
| OpenVM 2.1 | 32-bit (a 64-bit line is unreleased) | 512 MB | segments chain | cell counts in benchmark output | yes | 19.4 M (vendor post, older beta) |
| RISC Zero 3.1 | 32-bit | about 3 GB | segments chain | cycles only; every row costs the same | yes | about 1.1 M (measured by a third party, 2025) |
| Airbender | 32-bit | 32-bit addresses; program data only in ROM | about 2^30 cycles per run | not found | yes | 35 M (self-reported) |
| Jolt | 64-bit | 64-bit addresses | one proof of at most 2^31 cycles, no continuation | not collected | none (no CUDA code) | none |

## Reading the table

- **Jolt is out for now**: no CUDA prover, and one reply would need 6 to 12 separate proofs with nothing to
  join them.
- **Airbender is the fastest on its own figures but the hardest fit**: 32-bit, one run holds about a tenth of
  what one GPT-2 reply needs under design 2, and it does not load initialised program data. Which code
  produces its published rate is also unclear (`05-open-questions.md`, Q13).
- **RISC Zero is the slowest by a wide margin** on third-party figures, and 32-bit.
- **OpenVM is the best home for design 3**, because an extension can be added without forking it. For
  design 2 its 32-bit registers make the check dearer, and 512 MB is enough for GPT-2 but not for a large
  model. Its 64-bit line would change this when released.
- **ZisK is the real alternative to SP1.** It is 64-bit, has a GPU prover and a cost model, and targets 128
  bits. Its limits are tighter: 512 MB of RAM and 2^36 steps are fine for GPT-2 and would force a split for
  anything much larger.
- **SP1** meets every need. Its published speed is mid-table, so it is not the choice that gives the lowest
  multiple.

## Confirmed at milestone M0

Done on 21 Nov 2026 with SP1 6.10.0 (release tag `v6.10.0`, commit `d83ed91`) on an Apple M4 Pro laptop, in
SP1's local executor. Nothing was proved and no GPU was used. Commands and output:
`../research/runs/M0-exit-test.md`. Source references: `../research/evidence/sp1-findings.md`, section H.

| Question | Answer | Grade |
|---|---|---|
| Does the licence allow research use and publishing measurements? | Yes. SP1 and its GPU prover, including the prebuilt `sp1-gpu-server` binary, are "MIT OR Apache-2.0". No clause concerns benchmarks. This is a reading of the texts, not legal advice. A limit in NVIDIA's driver licence, which the proving host also needs, is open: see "What is not known" | read from the licence files at `d83ed91` |
| Does it install and run on arm64 macOS? | Yes: 1.3 GB under `~/.sp1`, no `sudo`. The executor on this platform is SP1's portable one; its faster native executor is for x86-64 Linux only | measured |
| Does a trivial guest execute with a cycle count? | Yes: 1,112 cycles for a guest that starts and stops | measured |
| Can a guest read 100 MB? | Yes, in 96 cycles: one buffer is two syscalls at any size. Summing it costs 4.00 cycles per byte; SHA-256 through the precompiles costs 3.41 cycles per byte. An 800 MB buffer was also read | the runs are measured; the 96 cycles and the two per-byte rates are derived from their cycle counts (`model/m0_sp1.py`) |
| Do hints work? | Yes, through the input stream. A guest that checks a hinted quotient accepts the honest hint and exits with code 1 on a wrong one | measured |
| How fast is the executor? | 6.1 x 10^7 to 1.0 x 10^8 cycles per second with gas estimation, which is the mode that reports cycle counts; 8.8 x 10^7 to 2.4 x 10^8 without | with gas estimation: measured. Without: derived, the cycle count of the run with it over the wall time of the run without. One run each. Over the recorded runs of a case, nine for most, the slowest was 0.4 to 3.9 % above the fastest, and 16.0 % for the largest case, hash-and-sum with gas estimation |

Two things M0 found that the estimates did not have:

- **SP1's reported prover gas leaves out the initialise and finalise rows of memory.** Every 8-byte word of
  input pays one of each, with one `Global` row each: 542 trace cells per word, 6.8 x 10^9 cells for 100 MB,
  or 1.4 x 10^8 PGU by SP1's own gas formula (derived, `model/m0_sp1.py`). The guest that only reads 100 MB
  reports 3,267 PGU. Any cost taken from SP1's gas for a program with large inputs has to add these rows.
- **Hashing is cheap in cycles and dear in gas.** One 64-byte SHA-256 block is 218 cycles but 812 PGU
  (derived from the measured runs). Cycle counts alone understate the cost of hashing weights and hints:
  the hash run costs 3.72 PGU per cycle, the sum loop 1.07 (derived; `05-open-questions.md`, Q3).

## Seen at milestone M2

Done on 22 Nov 2026 with the same SP1 release on the same laptop, in the local executor; nothing was
proved. The guest computes the whole forward pass of the integer GPT-2 124M itself (design 1). Commands
and output: `../research/runs/M2-exit-test.md`; derived figures: `python3 -I model/m2_guest.py`; source
references: `../research/evidence/sp1-findings.md`, section H8. These are measurements of this project's
guest program, not a benchmark of SP1.

| Question | Answer | Grade |
|---|---|---|
| Does a long single execution work? | Yes: 24,147,804,228 cycles in one execution, with a weights file of 128,057,104 bytes as input | measured |
| How fast is the executor on this workload? | 9.85 x 10^7 cycles per second with gas estimation, inside the 6.1 x 10^7 to 1.0 x 10^8 of the M0 runs; the run took 245.1 s. With gas estimation off the same request took 235.1 s | the times measured, one run each; the rate derived |
| Does the executor's memory grow with the length of a run? | Not over this range: the peak memory footprint was 4.85, 4.86 and 5.30 GB for runs of 1,928,693,396, 6,358,752,199 and 24,147,804,228 cycles with gas estimation on, and 0.69 GB with it off | measured, one run each; the GB derived |
| Can the cycles of one part of a guest be counted? | Yes, with SP1's cycle tracker: the guest writes two marker lines around a region and the executor reports the cycles between them. It needs the feature `profiling` of `sp1-sdk`. A pair of markers costs 6 cycles when written as two plain `write` calls | measured; the mechanism read in the source at `d83ed91` |
| Does SHA-256 cost in the real guest what the spike said? | In cycles, yes: 3.406 per byte for the weights file, the rate of the M0 run | derived from measured cycles |

Two things to keep in mind when reading SP1's figures for this guest:

- **The cycle tracker counts cycles, not gas.** The prover gas of the run is known only as a whole:
  23,056,097,599 PGU, 0.955 per cycle (derived). SP1's cost table prices the guest's inner loop at 0.863
  PGU per instruction (derived from the table at `d83ed91`).
- **The guest's binary depends on where it was built.** It holds the paths of the checkout, so two
  checkouts give different files. The cycle counts were the same in every recorded run. A build pinned
  for a reproducible program identity, which a verifier needs, was not attempted.

## What would change the choice

1. Proving at milestone M5 shows that SP1's GPU prover cannot handle this workload in the memory of a rented
   GPU host. Then ZisK.
2. The plan moves to design 3. Then OpenVM, once its 64-bit line is released.
3. A second zkVM is wanted to show the guest library is portable. Then ZisK, for the same word size.

The first two reasons listed before M0, the licence and the practicality of large inputs and hints, are
settled for SP1. The limit in NVIDIA's driver licence described under "What is not known" is in NVIDIA's
terms, not in SP1's. On what was read it is a question about which GPU to rent, not about which zkVM;
whether the GPU provers of the other five can run without that driver was not checked.

## What is not known

- Whether the published speeds carry over to this workload on any of the six (Q4).
- Host memory and GPU memory needed to prove shards of this size on SP1. SP1's documentation asks for
  x86-64 Linux, the CUDA 12 runtime and at least 24 GB of GPU memory; none of it was run.
- How the executor's memory use behaves on runs with large inputs that are all read. With gas estimation
  on, the peak memory footprint was 8.10 to 9.24 GB over nine runs of the 100 MB hash-and-sum case and
  8.45 GB for a 400 MB sum, on a 24 GB machine (measured; `../research/runs/M0-exit-test.md`, sections 6
  to 8). Inside the test suite that case peaked at 8.27 to 9.24 GB over three runs, the 9.24 GB directly
  after a build; in five repeats on its own it peaked at 8.10 to 8.21 GB. The long run of milestone M2,
  2.4 x 10^10 cycles with 128 MB of input, stayed at 5.30 GB (measured), so the length of a run alone
  does not raise it. A buffer of 800 MB, a little more than the 0.78 GB of hints of a full GPT-2
  request, was read with gas estimation on but not summed or hashed; a run that reads that much and
  hashes it is for milestone M3.
- How much the 32-bit penalty for the check really is. It was reasoned, not measured. M0 measured the
  64-bit side only (Q2).
- The licences of the other five GPU provers (Q18). Only SP1's was read.
- Whether the GPU that the estimates assume may be used as rented. A host that runs SP1's GPU prover
  needs NVIDIA's driver, and section 2.8 of the driver's licence (text marked "v. February 25, 2025",
  fetched 21 Nov 2026) says: "You agree that GeForce or Titan SOFTWARE: (i) is licensed for use only on
  GeForce or Titan hardware products you own, and (ii) is not licensed for datacenter deployment." The
  estimates price proving on rented RTX 5090 cards, which are GeForce products. Whether section 2.8
  reaches the driver on a rented Linux host was not established. The choice of rented GPU at M5 has to
  be checked against it. On a card outside the GeForce line the rental price and the published rate
  used in the estimates would both change. No rental price was collected for such a card, and the
  measured SP1 rates on one are for the previous generation: 2.37 M cycles per second for SP1 5.2.3 on
  one L40S, measured by a third party (`01-baseline.md`, section 3.4). Quotes of the licence:
  `../research/evidence/sp1-findings.md`, section H1; Q18.
- The terms of the GPU rental provider to be used at M5.
