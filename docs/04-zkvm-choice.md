# 04. Which zkVM first, and why SP1

Written 21 Nov 2026, updated the same day after milestone M0, on 22 Nov 2026 after milestones M2, M3
and M4 and part A of M5, and on 23 Nov 2026 after part B of M5 and after milestone M6. The comparison is a reasoned choice, not a measurement: every fact in the table is taken from
`01-baseline.md` section 3 and the evidence files, and the judgement is ours. What M0 then checked on SP1
itself is in "Confirmed at milestone M0" below, what the first long run showed in "Seen at milestone M2",
what the checked guest with its large hints showed in "Seen at milestone M3", what changed inputs showed
in "Seen at milestone M4", what the first proofs showed in "Seen at part A of milestone M5", what a
proof of GPT-2 on a GPU showed in "Seen at part B of milestone M5", and what the proof of the full request
showed in "Seen at milestone M6".

## Short answer

SP1 is the first zkVM (`plan/DECISIONS.md`, D-007). It was chosen because it has the least friction for
design 2, not because it is the fastest. It is the only one of the six that is 64-bit, can address a whole
model, has no stated limit on the length of one execution, publishes its own cost model, and has a CUDA
prover. Milestone M0 read the licence of its GPU prover and ran its executor on the development machine;
neither turned up a reason to switch. Milestone M2 ran the whole integer GPT-2 as ordinary code in that
executor, 2.4 x 10^10 cycles in one execution, and did not either. Milestone M3 ran design 2 itself there,
with 0.78 GB of hints for a full request, and did not either. Part A of milestone M5 made SP1's first
proofs here, of a synthetic model on a CPU, which say nothing about GPT-2 or a GPU. Part B ran SP1's GPU
prover on a rented NVIDIA L40S and proved GPT-2 124M on a request of 16 + 16 tokens and on one of 64 + 64; it
did not turn up a reason to switch either. Milestone M6 proved the full request of 512 + 512 tokens, once, on
a machine of the same kind, and did not either.

## What design 2 needs from a zkVM

| Need | Why it matters for design 2 |
|---|---|
| 64-bit registers | The check multiplies by random numbers in a 61-bit field. On a 64-bit machine that is a few instructions per product; on a 32-bit machine several times more. |
| Enough guest memory | GPT-2's integer weights file is 128.1 MB (128,057,104 bytes, measured at milestone M1), and every matmul result arrives as a hint. Larger models need far more. |
| A long single execution | Design 2 on GPT-2 was estimated at 1.3 x 10^10 to 2.6 x 10^10 cycles for one reply before milestone M3. The run of M3 took 22,108,731,834 cycles for a request of 512 + 512 tokens (measured, `../research/runs/M3-exit-test.md`). |
| Cost visible without a GPU | The first five milestones measure cycles on a laptop. A published cost model turns cycles into expected proving cost. |
| A GPU prover | The yardstick is GPU time. |
| An accelerated hash | The guest hashes the weights and all hints. |

## The six, against those needs

| | Registers | Guest memory | Length of one execution | Cost model published | GPU prover | Published speed, cycles/s per GPU |
|---|---|---|---|---|---|---|
| **SP1 6.x** | 64-bit | 48-bit addresses; holds 8 GB by address space | shards chain; no cap found (its hosted network caps a request at 10^12 gas: its FAQ, fetched 20 Nov 2026, `../research/evidence/sp1-findings.md`, E1) | yes: columns and constraints per instruction, "prover gas" | yes, CUDA | 7.8 M (self-reported) |
| ZisK 1.4 | 64-bit | RAM 512 MB, input under 2 GB | 2^36 steps (6.9 x 10^10) | yes: cost units per operation | yes | 6.7 M (self-reported); 3.6 M measured by a third party on an older version |
| OpenVM 2.1 | 32-bit (a 64-bit line is unreleased) | 512 MB | segments chain | cell counts in benchmark output | yes | 19.4 M (vendor post, older beta) |
| RISC Zero 3.1 | 32-bit | about 3 GB | segments chain | cycles only; every row costs the same | yes | about 1.1 M (measured by a third party, 2025) |
| Airbender | 32-bit | 32-bit addresses; program data only in ROM | about 2^30 cycles per run | not found | yes | 35 M (self-reported) |
| Jolt | 64-bit | 64-bit addresses | one proof of at most 2^31 cycles, no continuation | not collected | none (no CUDA code) | none |

## Reading the table

- **Jolt is out for now**: no CUDA prover, and one reply of GPT-2 would need 6 to 12 separate proofs with
  nothing to join them (derived here from its limit of 2^31 cycles and this project's cycle counts; an estimate
  for a workload it was not built for, not a measurement of Jolt).
- **Airbender is the fastest on its own figures but the hardest fit**: 32-bit, one run holds about a tenth of
  what one GPT-2 reply needs under design 2, and it does not load initialised program data. Which code
  produces its published rate is also unclear (`05-open-questions.md`, Q13).
- **RISC Zero has the lowest rate of the three that have third-party figures** (SP1, ZisK and RISC Zero;
  measured in 2025 on Ethereum blocks, on versions older than the row's: `01-baseline.md`, section 3.4), and is
  32-bit. Airbender and OpenVM have self-reported rates only, and Jolt none, so this is not a ranking of the six.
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
| Does the executor's memory grow with the length of a run? | Not clearly over this range. The peak memory footprint was 4.85 and 4.86 GB for runs of 1,928,693,396 and 6,358,752,199 cycles, and 5.30 and 5.12 GB for two runs of 24,147,804,228 cycles, all with gas estimation on; 0.69 GB with it off. These are single runs, and two runs of the same request differed by several percent, so a small growth can be neither read from them nor excluded | measured, one run each; the GB derived |
| Can the cycles of one part of a guest be counted? | Yes, with SP1's cycle tracker: the guest writes two marker lines around a region and the executor reports the cycles between them. It needs the feature `profiling` of `sp1-sdk`. A pair of markers costs 6 cycles when written as two plain `write` calls | measured; the mechanism read in the source at `d83ed91` |
| Does SHA-256 cost in the real guest what the spike said? | In cycles, yes: 3.406 per byte for the weights file, the rate of the M0 run | derived from measured cycles |

Two things to keep in mind when reading SP1's figures for this guest:

- **The cycle tracker counts cycles, not gas.** The prover gas of the run is known only as a whole:
  23,056,097,599 PGU, 0.955 per cycle (derived). SP1's cost table prices the guest's inner loop at 0.863
  PGU per instruction (derived from the table at `d83ed91`).
- **The guest's binary depends on where it was built.** It holds the paths of the checkout, so two
  checkouts give different files. The cycle counts were the same in every recorded run. A build pinned
  for a reproducible program identity, which a verifier needs, was not attempted. (Milestone M3 found
  that the prover gas was not the same, and made the program the same file in every folder: the last
  row of the table below.)

## Seen at milestone M3

Done on 22 Nov 2026 with the same SP1 release on the same laptop, in the local executor; nothing was
proved. The guest takes every matrix product of the integer GPT-2 124M as a hint and checks it
(design 2). Commands and output: `../research/runs/M3-exit-test.md`; derived figures:
`python3 -I model/m3_checked.py`; source references: `../research/evidence/sp1-findings.md`, section H9.
These are measurements of this project's guest program, not a benchmark of SP1.

| Question | Answer | Grade |
|---|---|---|
| Can a guest take 0.78 GB of hints? | Yes. The request of 512 + 512 tokens has 782,698,496 bytes of hints beside the 128,057,104 bytes of weights, 5.3 % of the 2^34 bytes a guest has for its input by default; the guest read, hashed and used all of them | measured; the share derived, the limit read in the source at `d83ed91` |
| Can the hints be used where they lie? | Yes. SP1 reads an input buffer to an address that is a multiple of eight, so the guest looks at the bytes as 32-bit integers without copying or decoding them; it checks the alignment first | measured that it works; the placement read in the source |
| How much memory does the executor take with large hints? | With gas estimation on, the peak memory footprint was 5.69 GB for a request of 16 + 16 tokens (15 MB of hints), 6.10 GB for 64 + 64 (65 MB), 11.21 GB for 256 + 256 (316 MB) and 11.98 GB for 512 + 512 (783 MB), on a machine with 24 GB | measured, one run each; the GB derived |
| How fast is the executor on this workload? | 8.80 x 10^7 to 9.96 x 10^7 cycles per second with gas estimation; the full request, 22,108,731,834 cycles, took 222.6 s | times measured, one run each; rates derived |
| What does a cycle of design 2 cost in SP1's gas? | 1.398 PGU on the short request and 1.417 on the full one, against 0.955 for the plain guest. With the gas of its three SHA-256 hashes taken out at the rate of the M0 run, the rest of the short checked run is at 0.983 PGU per cycle. That SHA-256 rows and field multiplications, which are wider than the rows of the plain guest's loop, are the cause is an explanation that fits these figures; it was not measured, because SP1 reports gas for a whole run only | derived from the measured cycles and gas; the figure without the hashes projected (`python3 -I model/m3_checked.py`) |
| Is the prover gas of a run fixed by its instructions and its input? | No: it also depends on the addresses the code lies at. SP1 counts a row of its table `StateBump` when an instruction that is not a branch or a jump runs on into the next 2^16 bytes of code. The guest's compiler wrote the path of the checkout into the program, in front of the code, so the program built in a folder with a longer path had its code at other addresses, and the request of 16 + 16 tokens reported 4,557,022,593 PGU in one folder and 4,557,022,592 in another, with the same cycles. Since the correction of the milestone the build keeps the folder out of the program, three folders build one file, and the gas is the same in all three | measured (`../research/runs/M3-exit-test.md`, sections 2, 5 and 8); the rule read in the source at `d83ed91` (`../research/evidence/sp1-findings.md`, section H10) |

One more thing to keep in mind: **SP1 tells a prover's bad input from a panic of the program by the exit
code.** A guest that reads past its input is halted with exit code 3, not 1. The guest of M3 panics, exit
code 1, when a check fails or the hints have the wrong length. Whether it should halt with code 3
instead was not looked into at M3. Milestone M4 read what SP1's source says about it: the next section.

## Seen at milestone M4

Done on 22 Nov 2026 with the same SP1 release on the same laptop, in the local executor; nothing was
proved. The checked guest of M3, unchanged, was run on inputs in which one thing was changed (tamper
tests). Commands and output: `../research/runs/M4-exit-test.md`; source references:
`../research/evidence/sp1-findings.md`, section H11. These are observations about this project's guest
program and about SP1's executor as this project uses it, not a benchmark of SP1.

| Question | Answer | Grade |
|---|---|---|
| How does the host learn that a guest stopped, and why? | Three ways. The exit code in the executor's report: 1 for a panic, 3 if SP1 halts a guest that reads past its input. The guest's standard error, which carries the message of the panic and the source file and line; SP1 hands the host the last 2 KiB of it through a channel. And the public values, which are empty if the guest commits them last, as this one does | read in the source at `d83ed91`; each seen in the runs |
| Is the exit code always in the report? | No. It is filled in by the executor that estimates gas. With gas estimation off the report says 0 whatever the guest did: a guest that panicked on a wrong hint was reported with exit code 1 with gas estimation on and 0 with it off | read in the source; measured (`crates/sp1/tests/tamper.rs`) |
| Does a guest that stops commit anything? | It commits what it wrote before it stopped: the halt hashes the public values written so far. This guest writes them as its last step, and every run that stopped had 0 bytes of public values | read in the source; measured in every case |
| What does SP1 say a hint check should end with? | Exit code 3, through `halt_invalid_hint`: "Patches should call this on any hint check that would otherwise panic, so a malicious prover cannot forge a "panicked" proof by feeding wrong hints." (SP1, `crates/zkvm/lib/src/lib.rs`, lines 28 to 30, at `d83ed91`). The comment speaks of SP1's patched cryptography crates; whether it is meant for guest programs in general was not asked of anyone | quoted from the source |
| Which exit codes do SP1's verifiers accept? | 0, unless the caller asks for another code and the build has the feature `experimental`. A run that ended with another code can be proved, and SP1's own test checks that such a proof is refused by default | read in the source; nothing of it was run here |

What this means for the build is written down as a record, not as a decision
(`../research/evidence/sp1-findings.md`, section H11, "What follows for milestones M5 and M6"): the
verifier must accept exit code 0 and nothing else; a run of this guest that stopped names no claim,
whatever its exit code; and so whether a failed check ends with 1 or with 3 changes nothing for such a
verifier. Whether the guest should follow SP1's convention all the same was open then; on 23 Nov 2026
the owner kept exit code 1 (`../plan/DECISIONS.md`, D-010, which settled P-9; `05-open-questions.md`,
Q24).

## Seen at part A of milestone M5

Done on 22 Nov 2026 with the same SP1 release on the same laptop, with SP1's CPU prover and at no cost.
The checked guest of M3, unchanged, was proved on a small synthetic model. Commands and output:
`../research/runs/M5-exit-test.md`, part A; source references: `../research/evidence/sp1-findings.md`,
section H12. These are observations about this project's programs and about SP1 as this project uses it,
not a benchmark of SP1; a CPU proof of a synthetic model does not predict a GPU proof of GPT-2.

| Question | Answer | Grade |
|---|---|---|
| Does SP1's CPU prover run on the development machine? | Yes: a compressed proof of 597,503 cycles in 37.281 s, with a peak memory footprint of 13.70 GB and one worker of each kind (peak resident memory 7.35 GB, and 10.34 GB in another run of the same proof). The number of workers is read from the environment; the memory with SP1's defaults was not recorded | measured, one run; the GB derived |
| How large is a compressed proof, and what verifies it? | 1,272,695 bytes here, 1,272,569 for a run with no public values. SP1's crate `sp1-verifier` verifies it, in 0.03 s for the whole command; it needs no SDK and no `protoc` and compiled in 20.21 s. It does not verify core proofs, which only the prover's own code does | measured; the last read in the source at `d83ed91` |
| Can a proof be bound to one program? | Yes, by the hash of the program's verifying key, which the verifier compares. A proof of another program, the trivial guest of M0, is refused for that and accepted with its own key | measured |
| Is a run that stopped refused? | Yes: it can be proved, and SP1's client and SP1's verifier crate refuse the proof unless built with the feature `experimental`, which nothing here turns on | measured |
| Is a proof file unique? | No. Two runs of the same command write different files. And one proof has more than one encoding, because SP1 reads a field element from any 32-bit word that stands for it; the verifier of this project refuses a file that is not the one encoding it would write itself | measured |
| Does the CUDA prover run on this machine? | No, as documented: it compiles, and SP1's launcher of the GPU server stops on anything but x86-64 | measured |

## Seen at part B of milestone M5

Recorded on 23 Nov 2026. The checked guest of M3, unchanged, was proved on 22 Nov 2026 with SP1 6.10.0's
CUDA prover on a rented GPU machine: one NVIDIA L40S with 46,068 MiB, driver 570.211.01, CUDA 12.8, Ubuntu
24.04.5. Commands, logs and output: `../research/runs/M5-exit-test.md`, part B; derived figures:
`python3 -I model/m5_proof.py`. These are measurements of this project's programs, not a benchmark of SP1 or of
the card. Two requests were proved, once each. The rows are about the proof of 16 + 16 tokens where they do not
name the other.

| Question | Answer | Grade |
|---|---|---|
| Can SP1's GPU prover prove design 2 on GPT-2 124M? | Yes, on a request of 16 + 16 tokens: a compressed proof of 1,272,787 bytes in 1048.124 s of proving and 19.284 s for the key, at the first attempt, accepted by the verifier of this project on the laptop. And on a request of 64 + 64 tokens: 1,273,171 bytes, 1441.584 s of proving and 20.610 s for the key, at the first attempt, accepted on the laptop too. Not tried: 512 + 512 tokens | measured, one proof of each |
| How fast is it on this workload? | 3,110,497 cycles and 4,347,790 PGU per second of proving, recursion included, one L40S; on 64 + 64 tokens 3,147,125 and 4,401,521. The published 7.83 M cycles per second per GPU is for RTX 5090 cards, Ethereum blocks and SP1 6.3.1 (asserted); the 2.37 M of an L40S is for SP1 5.2.3 and worst-case Ethereum blocks (a third party). See Q4 | derived; the others as graded |
| How much memory? | GPU memory in use at most 27,535 MiB in 205 samples (a peak between two samples is not seen); SP1's GPU server a peak resident memory of 24,663,805,952 bytes, the proving command 453,980,160. On 64 + 64 tokens 27,407 MiB in 281 samples, 25,245,364,224 and 553,431,040. Not read: processes that the server starts, as its native executor is said to (H12), so the machine's total is not known | measured |
| Is the GPU busy all the time? | No: 0 % utilisation in 75 of the 205 samples, 90 % or more in 32, 36.8 % on average over the samples; on 64 + 64 tokens 99 of 281, 35 and 36.5 %. The container had CPU time for 2304000 microseconds in each 100000 (reported by the session that made the run; not in the logs that were read). What limited the rate was not measured | samples measured, average derived |
| Does it work as its documentation says? | On the points that were tried, yes: the CUDA runtime from NVIDIA's package, the release server of SP1 6.10.0 (checked by SHA-256), Linux x86-64. The server, started by SP1's client, was ready in the time the client gives it, in each of the four proofs of the two runs. `/dev/shm` had 131,072,000 KiB; how much of it was used was not measured | read in the logs of the run |

## Seen at milestone M6

Made on 23 Nov 2026 and recorded the same day. The checked guest of M3, unchanged, was proved for the full
request of 512 + 512 tokens with SP1 6.10.0's CUDA prover, on a rented GPU machine whose set-up log prints the
card, driver, CUDA version, system, kernel and processors of the machine of part B: one NVIDIA L40S with 46,068
MiB, driver 570.211.01, CUDA 12.8, Ubuntu 24.04.5. Commands, logs and output: `../research/runs/M6-exit-test.md`;
derived figures: `python3 -I model/m5_proof.py --m6`. These are measurements of this project's programs, not a
benchmark of SP1 or of the card. One proof, made once.

| Question | Answer | Grade |
|---|---|---|
| Can SP1's GPU prover prove design 2 on the full request? | Yes: 22,108,731,834 cycles in SP1's executor at M3, here a compressed proof of 1,276,755 bytes in 6358.076 s of proving and 17.022 s for the key, at the first attempt, accepted by the verifier of this project on the laptop | measured, one proof |
| How fast is it? | 3,477,268 cycles and 4,927,720 PGU per second of proving, recursion included; that is 0.895 times the time that the rate of the proof of 16 + 16 tokens projects by cycles and 0.905 times what the proof of 64 + 64 projects | derived |
| How much memory? | GPU memory in use at most 27,249 MiB in 1241 samples, less than on the two short requests (a peak between two samples is not seen); SP1's GPU server a peak resident memory of 32,282,886,144 bytes, the proving command 2,487,296,000. Not read: processes that the server starts, so the machine's total is not known | measured |
| Is the GPU busy all the time? | No: 0 % utilisation in 317 of the 1241 samples, 90 % or more in 228, 45.4 % on average over the samples. What limited the rate was not measured | samples measured, average derived |
| Did a limit of SP1 stop it? | No limit was reached: one execution, one compressed proof, inside the time cap of 3 hours of the script. The limits of the container (CPU share, memory, `/dev/shm` beyond the 131,072,000 KiB that the set-up printed) were not recorded for this run | measured; what was not recorded says so |

## What would change the choice

1. Proving a request or a model that is not yet proved shows that SP1's GPU prover cannot handle it in the
   memory of a rented GPU host. Then ZisK. (The requests of 16 + 16, 64 + 64 and 512 + 512 tokens of GPT-2
   124M did not show that: "Seen at part B of milestone M5" and "Seen at milestone M6".)
2. The plan moves to design 3. Then OpenVM, once its 64-bit line is released.
3. A second zkVM is wanted to show the guest library is portable. Then ZisK, for the same word size.

The first two reasons listed before M0, the licence and the practicality of large inputs and hints, are
settled for SP1. The limit in NVIDIA's driver licence described under "What is not known" is in NVIDIA's
terms, not in SP1's. On what was read it is a question about which GPU to rent, not about which zkVM;
whether the GPU provers of the other five can run without that driver was not checked.

## What is not known

- Whether the published speeds carry over to this workload on any of the six (Q4). Three rates were derived
  from proofs made here, on SP1 and one model of card ("Seen at part B of milestone M5" and "Seen at milestone
  M6"); they are not published ones.
- Host memory and GPU memory needed to prove a larger model on SP1, and the total memory of the machine for
  any of the proofs made. SP1's documentation asks for x86-64 Linux, the CUDA 12 runtime and at least 24 GB
  of GPU memory. At part B of M5 the request of 16 + 16 tokens took at most 27,535 MiB of GPU memory in the
  samples and that of 64 + 64 at most 27,407, and at M6 that of 512 + 512 at most 27,249, on a card with
  46,068 MiB (measured); how a card with 24 GB would fare was not tried. The CPU proofs of part A of M5
  are of a small synthetic run and say nothing about it.
- How the executor's memory use behaves on runs with large inputs that are all read. With gas estimation
  on, the peak memory footprint was 8.10 to 9.24 GB over nine runs of the 100 MB hash-and-sum case and
  8.45 GB for a 400 MB sum, on a 24 GB machine (measured; `../research/runs/M0-exit-test.md`, sections 6
  to 8). Inside the test suite that case peaked at 8.27 to 9.24 GB over three runs, the 9.24 GB directly
  after a build; in five repeats on its own it peaked at 8.10 to 8.21 GB. The same case reached
  9,854,525,072 bytes when it ran inside the test suite at milestone M2, the largest recorded for it
  (measured; `../research/runs/M2-exit-test.md`, section 5). The long run of milestone M2, 2.4 x 10^10
  cycles with 128 MB of input, peaked at 5.30 GB in one recording and 5.12 GB in another (measured), so
  the length of a run alone does not raise it much. Milestone M3 then read and hashed the 0.78 GB of hints
  of a full GPT-2 request and peaked at 11.98 GB ("Seen at milestone M3"). Nothing here says what a larger
  input takes, or what proving takes.
- How much the 32-bit penalty for the check really is. It was reasoned, not measured. M0 measured the
  64-bit side only (Q2).
- The licences of the other five GPU provers (Q18). Only SP1's was read.
- Whether the GPU that the estimates assume may be used as rented. A host that runs SP1's GPU prover
  needs NVIDIA's driver, and section 2.8 of the driver's licence (text marked "v. February 25, 2025",
  fetched 21 Nov 2026) says: "You agree that GeForce or Titan SOFTWARE: (i) is licensed for use only on
  GeForce or Titan hardware products you own, and (ii) is not licensed for datacenter deployment." The
  estimates take a prover rate that was reported on RTX 5090 cards, which are GeForce products, and until
  27 Nov 2026 also a rental price for that card. Whether section 2.8
  reaches the driver on a rented Linux host was not established. For part B of M5 the card is therefore one
  outside that line, an NVIDIA L40S, and the check of it was recorded on 22 Nov 2026, with what it did not
  establish (`../research/evidence/sp1-findings.md`, section H13). On a card outside the GeForce line the
  published rate used in the estimates would change. No rental price of such a
  card is recorded in this repository. The SP1 rates on one are for another release or another workload than
  the published rate: 2.37 M cycles per second for SP1 5.2.3 on one L40S, measured by a third party
  (`01-baseline.md`, section 3.4), and 3,110,497 and 3,147,125 for this project's guest with SP1 6.10.0 on one
  L40S, at part B of M5, and 3,477,268 for the full request at M6 (derived). Quotes of the licence: `../research/evidence/sp1-findings.md`, section H1; Q18.
- Whether a clause on benchmarks in the terms of the GPU rental provider reaches a proving time measured on
  a rented machine and published. The terms were read on 22 Nov 2026 (section H13 of the same file); this is
  left to the owner.
