# Record of milestone M22: where the card's time goes

**State, 8 Dec 2026: done, on one rented L40S.** Milestone M22 is roadmap item 16
([`../../plan/ROADMAP.md`](../../plan/ROADMAP.md); the plan is section 13 of
[`../../docs/07-stage4-build-b.md`](../../docs/07-stage4-build-b.md)). Milestone M20 proved GPT-2 124M's full request
`tests/requests/gpt2-512x512.txt`, 512 + 512 tokens, with build B on one L40S in 395.376 s, and timed each phase as a
whole, the card's work together with the CPUs' work inside it. This milestone times them apart, on one L40S, without
changing a byte of the proof: each function of the card's table is timed, and the same request is proved in two ways
on one machine, M20's and one that reads the lookups' inputs on the card. Its exit: a record that splits each phase
into the card's work, the host's work and the moving of data, and names what the zero-checks' 116 s were.

One run on one machine serves three milestones, to rent one machine where three would repeat the same set-up: this
record holds the whole run; milestone M23 (roadmap item 17) reads its exit test, and milestone M24 (item 18) its step
of SP1, in their own records (`M23-card.md`, `M24-guest.md`).

GPU-hours: 0.875 for this record's two machines (derived, the MACHINE lines below), of the maintainer's cap of 4 for
items 16 to 19; `model/m22_card.py` gives the four items' together. Only GPT-2 124M. No rental provider is named here
and no price is given (D-014).

No security claim is made for anything in this record. VERIFIED means that SP1's verifier accepts the proof for the
program it names and that the public values are the claim, C and the model's sizes. Nothing here says that the tensor
proof, a digest or a check is sound or secure, and no parameter is claimed to give any level of security. The card's
times are set beside serving on a card of the same model only, and beside no other system.

Every number below is graded:
- **measured**, with its command in the sections after the summary;
- **derived** by `model/m22_card.py` from the RESULT lines of this record, with the serving time of M12's third
  machine (measured, another machine with an L40S) and SP1's smallest proof there (measured);
- **projected**: the arithmetic of 8 Dec's plan, in the last section, set beside the measured figures.

Words used below. The **card's table** is the list of functions the prover calls for the card's passes
(`crates/tensor-card`). A **profiled** run is one in which each of those functions is timed and waited to its end. In
a profiled run a phase's time is split in three: **the card's work** (the time inside the table's computing
functions), **moving** (the functions that take, free, fill or copy the card's memory, to and from the host) and
**the host's work** (the rest: the machine's CPUs between the calls). **M20's way** lays the inputs of each domain
out on the CPUs and sends them to the card; **the card's way** keeps the witness's cells on the card and reads the
inputs there.

## What was found

**Where M20's time went** (measured on one L40S, the run `host-profile`: M20's way, every function timed; the split
derived by `model/m22_card.py`):

| Phase, M20's way | Seconds | The card's work | Moving | The host's work | Grade |
|---|---|---|---|---|---|
| The witness | 129.192 | 0.000 | 0.000 | 129.192 | measured; derived |
| Commitment of the request | 30.480 | 1.585 | 1.792 | 27.103 | measured; derived |
| The trees' leaves | 92.506 | 0.545 | 1.960 | 90.001 | measured; derived |
| Lookup arguments | 5.952 | 5.695 | 0.198 | 0.059 | measured; derived |
| Zero-checks | 116.275 | 3.800 | 2.609 | 109.866 | measured; derived |
| Products (no call of the table) | 4.575 | 0.000 | 0.000 | 4.575 | measured |
| Batching | 3.934 | 3.258 | 0.082 | 0.594 | measured; derived |
| The two openings | 14.336 | 1.637 | 0.502 | 12.197 | measured; derived |
| **The witness and the proof** | **397.317** | **16.520, 4.2 %** | **7.143, 1.8 %** | **373.587, 94.0 %** | measured; derived |

- **The card worked for 16.5 s of 397.3 s.** In M20's way 94.0 % of the request's time is the machine's CPUs', and
  the card waits for them. The same request in M20's way without the profile took 394.475 s on this machine (the run
  `host`; M20's own run, on another machine with an L40S, took 395.376 s): timing every function and waiting for
  each added little.
- **The zero-checks' 116 s are the CPUs laying out each domain's inputs.** Of the 116.275 s, 99.952 s are the host
  reading every input of every domain out of the committed cells into a vector, entry by entry
  (`zero-checks: the inputs laid out by the host`), 7.211 s are the host evaluating the boxes' values at the
  zero-checks' points, and 2.609 s move those vectors to the card. The card's own work, the rounds and the folds of
  every zero-check, is 3.800 s. The trees' leaves are the same story: 87.702 s of their 92.506 s lay the same inputs
  out a first time, for the lookup arguments' leaves. The witness's largest part, the uses of the tables' rows
  (101.224 s), is a third pass over the same inputs, on the CPUs, to count which row of which table each lookup
  uses.
- **Fixed: the inputs are read on the card.** In the card's way the card keeps the witness's cells from the moment
  they are made, reads each domain's inputs from them there (`gather_in`), counts the tables' rows there
  (`collect`), makes the commitment's columns from them there, and computes the boxes' values there. On the same
  machine (measured; the split derived):

| Phase, the card's way (the run `card-profile`) | Seconds | The card's work | Moving | The host's work | In M20's way |
|---|---|---|---|---|---|
| The witness | 30.778 | 0.889 | 1.779 | 28.110 | 129.192 |
| Commitment of the request | 13.701 | 1.689 | 0.618 | 11.394 | 30.480 |
| The trees' leaves | 0.786 | 0.681 | 0.055 | 0.050 | 92.506 |
| Lookup arguments | 6.147 | 5.707 | 0.380 | 0.060 | 5.952 |
| Zero-checks | 5.088 | 4.291 | 0.533 | 0.264 | 116.275 |
| Products (no call of the table) | 4.598 | 0.000 | 0.000 | 4.598 | 4.575 |
| Batching | 3.978 | 3.295 | 0.088 | 0.595 | 3.934 |
| The two openings | 14.309 | 1.639 | 0.491 | 12.179 | 14.336 |
| **The witness and the proof** | **79.454** | **18.191, 22.9 %** | **3.944, 5.0 %** | **57.250, 72.1 %** | **397.317** |

- **The request's time, the two ways on one machine, without the profile**: 394.475 s in M20's way (the run `host`)
  and 77.656 s in the card's way (the exit test), 0.197 of it (measured; derived). Milestone M23's record sets the
  two side by side, part by part.
- **The proof's bytes did not change.** The exit test's proof and the three runs' proofs are the same file, byte for
  byte (`cmp` on the machine, the lines TIMES), and its SHA-256, `ee299cfa…6859`, is the one of M20's and M21's
  proofs. A timer that changed a byte would have stopped the script; none did, and none was taken out.
- **What is still the CPUs' in the card's way**: 57.250 s of the 79.454 s. The witness's cells and the products'
  outputs (23.102 s) and the forward pass (4.852 s); the Merkle trees of the commitment and of the two openings,
  which the CPUs hash (22.887 s, inside the commitment's and the openings' host's work); the products' sumchecks
  (4.598 s). These are what a further step would move (roadmap, "Next").
- **The exit test** passed on this machine, as M20's exit test reads: the card's check before any time; the reply
  the request file's; the proof accepted natively; SP1's compressed proof of the whole request's verifier made on the
  card and VERIFIED there and on the laptop; the guest's eight stages on the laptop with exit code 0 and the public
  values the claim, C and the sizes. Its request took 77.656 s and SP1's step 29.369 s: 107.025 s, 4,045 times the
  serving time of M12's third machine (derived), where M20's run was at 16,575 times; the controls, SP1's smallest
  proof over that of M12's third machine, are 1.024 here and 0.999 on M20's machine. The guest program of this run is
  not M19's: it is the lighter one of milestone M24, whose record gives its exit test and its tamper cases; the
  tensor proof and the prover are not changed by it.
- **Found on the way: the card's table kept its scratch memory for one caller, and the card's check ran two tests at
  once.** The first machine of this milestone stopped at the card's check, before any time was taken, as the script
  is made to: on the synthetic models a round of a zero-check did not hold with the card's table, while GPT-2's
  request of 16 + 16 tokens passed (the section "The first machine" below). The card's build of the table holds
  small buffers, the encoders' tables and their working buffers in the build, not in the caller: two threads in the
  table at once read each other's parameters and sums. The prover calls the table from one thread; the check's two
  tests did not, and M22's check is longer than M20's and M21's, so the two tests met on the card where before the
  shorter one had ended first. Since commit `8058e34` every function of the card's table takes one lock for its whole
  call, and on a card the check's tests take turns. The second machine's check passed with it. What was not done: no
  run isolated the two threads as the cause on a card. It is what the code shows, the laptop could not reproduce the
  failure with the host's table (which has no such memory) at four numbers of threads or with its buffers filled with
  a pattern, and the failure did not return; the runs of M20 and M21 themselves, one thread each, were not exposed,
  and their proofs were verified.
- **Beside 8 Dec's plan** (projected; the last section). The plan's arithmetic for this card was 15.57 s for the
  tensor proof (M16's projection) and 43.179 s for SP1's step as M20 measured it, 2,220 times serving. Measured here:
  77.656 s and 29.369 s, 4,045 times. M16's projection timed the passes alone, on synthetic input, and put the
  witness at the serving run's share of a card's peak rates; here 57 s of the request are still the CPUs'.
- **No security claim**, as above. The times predict nothing for other cards.

## What was not measured, and what is left open

- **One run of each way.** Each of the four proofs of the request on this machine was made once; no spread of the
  times is known, beyond what the pairs show (394.475 s and 397.317 s in M20's way, 77.656 s and 79.454 s in the
  card's).
- **A profiled run is not a request's time.** The profile waits for the card after each function, so the host cannot
  work while the card does. Here the profiled runs took 397.317 s against 394.475 s in M20's way and 79.454 s against
  77.656 s in the card's; the request's times are those of the runs without it.
- **The host's work is the rest of a phase**, not a timed part: the phase's time less the time inside the table's
  functions. The parts the passes time apart (`card_host`, `card_part`) name most of it.
- **The kernels inside one function were not timed apart.** A function of the table is the unit: for instance
  `encode` is the widening of a column and its transform, timed together.
- **Another machine's serving time.** The multiple divides by the serving time of M12's third machine, as M20's did;
  no serving run was made on this machine.
- **The cause of the first machine's stop was not isolated on a card**, as said above.
- **The tamper cases** are those of milestone M24's record, on M18's request at a piece of 2^22: they say nothing
  about changes that were not tried, and none was tried on this card's proof.
- **Gemma 3 270M** was not proved on a card.
- **No security claim**, as above.

## What was built

| Part | Where | What it is |
|---|---|---|
| The timers | `crates/tensor-card/src/profile.rs` (`timed`, `scope`, `report`) | a table whose every function calls the table it wraps, waits for the card's work, and adds the time to its total under the phase the engine named; the functions and their arguments are the wrapped table's, so the proof is the same |
| The two ways | `crates/tensor-card/src/engine.rs` (`Lay::Host`, `Lay::Card`, `Cells`, `Counter`) | M20's way, unchanged; and the card's: the witness's cells held in the table's memory from the witness on, a domain's inputs read from them there, the tables' rows counted there, the commitment's columns made there from the cells, the boxes' values computed there |
| The card's new passes | `crates/tensor-card/include/card/passes.cuh`, `relations.cuh` (`gather_at`, `collect_at`, `Collect`), `cuda/card.cu`, `ffi/host.cpp` | an input read through a column's boxes and a map; a domain's uses of the tables' rows, as `collect` of `crates/tensor/model-prove` counts them, with the exceptions kept; compiled for the host and the card from the same text |
| The prover's hooks | `crates/tensor/model-prove/src/engine.rs`, `prover.rs`, `witness.rs`, `commit.rs` | the engine is told the cells when the witness has them and may count the rows' uses; the zero-check's inputs come through the engine; the CPU prover does what it did |
| One caller at a time | `crates/tensor-card/cuda/card.cu` (`ONE_CALLER`), `tests/engine.rs` (`turn`), `ffi/host.cpp` (`cardh_poison`) | the lock of the card's table; the check's tests take turns on a card and name each run; the host's table can fill each buffer with a pattern when it is made and when it is freed, as a card's memory holds what was there |
| The commands | `crates/tensor-host/src/card.rs` | `tensor card-prove WEIGHTS REQUEST PIECE PROOF CLAIM [host\|card] [profile]`: the way (default `card`) and the profile; its lines `card_part` and `card_func` |
| The kit | `scripts/m20-gpu.sh --time` (step 7), `tests/m20/test_scripts.py`, `model/m22_card.py`, `tests/stage4/test_m22_card.py` | after the exit test, the request proved three times more (`host`, `host profile`, `card profile`), each proof compared with the exit test's byte for byte; the figures and their tests |

The card's check holds the three ways (the host's layout, the card's layout, the card's layout with its count) and
the timed table to the CPU prover's proof, word for word, on the synthetic models at pieces that cut domains, and the
first and the third on GPT-2's request of 16 + 16 tokens (`crates/tensor-card/tests/engine.rs`).

Neither recorded program changed. Nothing under `crates/claim` or `crates/tensor/verify` changed.

## How to read it

- The lines under `## Card 1: NVIDIA L40S` are those the card's run saved (`scripts/m20-gpu.sh`, its results'
  files), copied without change but for the machine's paths; those under `## The laptop` are the laptop's commands on
  the card's files; each `## Time run: NAME` holds the lines of one run of step 7, named by its options. A line
  `card_func` gives, for one phase (`scope`) and one function of the table, its calls and the seconds inside it.
  `model/m22_card.py` reads all of them and refuses a record whose figures do not hold together
  (`tests/stage4/test_m22_card.py` changes copies of made-up records and checks that each change is refused).
- The MACHINE lines are the laptop's clock at the machine's creation and at its release.

## How it was run

- **The code.** Commit `9eac70c` of milestone M24's branch: this milestone's code (`c5bb1eb`, with `8058e34`, the
  lock) and, on top of it, the lighter guest of M24, which changes neither the prover nor the proof. On the laptop
  `scripts/m20-bundle.sh` ran `scripts/m20-local.sh`, which passed, then the machine's build from the bundle's
  archive alone, and wrote `out/m20/m20-bundle.tar`: 152,064,000 bytes, SHA-256
  `c40dc014d5d7238eae055d21e98ee0f21581b5fa7a4657d7aa3ce431a6984cb5`.
- **The machine.** A rented virtual machine with one L40S, 16 CPUs of which the run took 15, 94 GiB of memory and
  200 GiB of disk, with Ubuntu 24.04, NVIDIA's driver 570 and CUDA 12.8. Before the bundle was copied to it, commands
  outside this repository checked the card and its compute capability, nvcc, the CPUs, the memory, the disk, and that
  the hosts M5's set-up downloads from answered. The bundle was copied in eight parts at once, joined on the machine,
  and its SHA-256 compared there; the run started with:

  ```
  cd ~ && tar xf m20-bundle.tar && cd m20-bundle
  export PATH=/usr/local/cuda/bin:$PATH
  bash m20-gpu.sh --time
  ```

  `scripts/m20-gpu.sh` ran each step its header describes, as for M20, then step 7: the request proved three times
  more under `taskset` on the same 15 CPUs and `/usr/bin/time -v`, with the options `host`, `host profile` and
  `card profile`, each proof compared with the exit test's by `cmp`. The laptop copied `m20-results.tar` after each
  step and, once the log's last line was `M20 GPU DONE`, the results and `m20-gpu.log`, then released the machine.
- **What did not go as planned.** The first machine, with the bundle of commit `bb98b0f` (152,043,520 bytes, SHA-256
  `e08023adf6e7168bfa8f4808ba6fdb437a7b3b86f62d0da38b440077807324b6`), stopped at the card's check (above, and the
  section "The first machine"); it was released once its log was copied, and counts in the GPU-hours (0.276).
- **Why one run for three milestones.** The timing runs need the exit test before them (each proof is compared with
  its proof), item 17's exit test is that exit test, and item 18's step of SP1 is its last step: three rentals would
  have made SP1's set-up, the build and the card's check three times (the steps' times are in the log below).
- Nothing of the rental but its GPU-hours is in this record (D-014).

## The machines

One line a rented machine: the laptop's clock (UTC) when the command that created it was sent, and once the command
that released it had returned; `run` names the card's section of its run, or says where it stopped.
`model/m22_card.py` derives the GPU-hours from these lines and from those of the other records of items 16 to 19:
0.875 here, of the cap of 4 that the maintainer set for the four items (derived; not a billed figure).

```
MACHINE card="NVIDIA L40S" created=2026-12-08T18:14:38Z released=2026-12-08T18:31:11Z run=stopped-at-the-check
MACHINE card="NVIDIA L40S" created=2026-12-08T18:51:30Z released=2026-12-08T19:27:26Z run=card1
```

## Card 1: NVIDIA L40S

The steps of the run as its log `m20-gpu.log` dates them (UTC):

```
== 2026-12-08T18:55:28Z the bundle
commit: 9eac70c54480f24c58f96245ea381538dfe4c369
== 2026-12-08T18:55:28Z the card
== 2026-12-08T18:56:06Z the CPUs and the memory
== 2026-12-08T18:56:06Z SP1's set-up and the control: SP1's smallest compressed proof, through the scripts of milestone M5
== 2026-12-08T19:00:08Z the build: the guest programs of the bundle, crates/tensor-host with the card's passes for sm_89
== 2026-12-08T19:02:35Z the card's check: its passes against the CPU prover, word for word
== 2026-12-08T19:07:53Z the full request at a piece of 2^28, the card's passes, 15 CPUs
== 2026-12-08T19:09:35Z SP1's compressed proof of the whole request's verifier, on the card
== 2026-12-08T19:10:19Z SP1's verifier on this machine's CPU
== 2026-12-08T19:10:23Z where the card's time goes: the host's layout, and each layout with every function timed
M20 GPU DONE (2026-12-08T19:26:07Z)
```

The machine's `card.txt`, `cpus.txt`, `nvcc.txt`, `build.txt` and `model-program.txt`:

```
name, compute_cap, memory.total [MiB], driver_version, clocks.max.sm [MHz], clocks.max.memory [MHz], power.limit [W], pcie.link.gen.max, pcie.link.width.max
NVIDIA L40S, 8.9, 46068 MiB, 570.211.01, 2520 MHz, 9001 MHz, 350.00 W, 4, 16
CPUS n=15 list=0,1,2,3,4,5,6,7,8,9,10,11,12,13,14 allowed=16 model="AMD EPYC-Genoa Processor" memory_kib=98873384
DISK free_kib=180006180
Cuda compilation tools, release 12.8, V12.8.93
Build cuda_12.8.r12.8/compiler.35583870_0
NVCC card.cu sm_89 built in 38 s
cargo 1.99.0 (5f94df478 2026-08-27)
rustc 1.99.0 (b940084d7 2026-09-28)
BUILD sm_89 build_s=145 tensor_sha256=3ae0781a312a643ebda6ae87e7db1ed48644cd342e9eecd7c016076bcf666901
RESULT model_program bytes=857296 sha256=aecc1086a667e3088b4ff5167c41d982f763d36e299352426662c3e70c391371 vkey=0x000e8c89f9b29ef46ddac2e85668dff44158bdef5d6c76e3931bf43aa107d8a6
```

The lines of M5's set-up and of the control, SP1's smallest compressed proof, from their logs:

```
rustc 1.99.0 (b940084d7 2026-09-28)
libcudart.so.12: found on the system
sp1-gpu-server --version: 6.10.0
PROGRAM bytes=206464 sha256=7a0edb4884947c4f130abf306d0d6824838587b7113274ca730d7afe5b2b08ae
IDENTICAL: the program and its verifying key, computed on this machine, are the recorded ones
PROGRAM bytes=223344 sha256=452ebb60747c0d6c26af8822b7df122c86e9073560834ae8d6f6898621e420db
IDENTICAL: the second program and its verifying key, computed on this machine, are the recorded ones
SET UP. Next: scripts/m5-gpu-run.sh
RUN proof=smallest label=control cpus=15 cpu_list=0,1,2,3,4,5,6,7,8,9,10,11,12,13,14 cpus_allowed=16 cpu_quota=none
AFFINITY proof=smallest prove=0-14 gpu_server=0-14
RESULT prove prover=cuda kind=compressed mode=checked prompt=4 reply=5 weights_bytes=5944 hints_bytes=8144 cycles=not-counted gas=not-counted client_s=0.631 setup_s=14.143 prove_s=1.645 sp1_verify_s=0.048 peak_rss_bytes=40939520 gpu_server_peak_rss_bytes=12479287296 proof_bytes=1272703 public_values_bytes=134 vkey=0x00367bc866312a25d0d138a577695815130880f4ba811b03f1c12ae7b6dada82 requests=1
VERIFIED
CONTAINER proof=smallest samples=3 mean_cpus=1.24 periods=0 throttled_periods=0 throttled_s=0.000
GPU RUN DONE: 1 proof(s) made and verified, 21 s
```

The card's check (`check.txt`), its passes against the CPU prover:

```
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test the_tables_passes_give_the_cpus_proof_on_gpt2_at_16_and_16 has been running for over 60 seconds
test the_tables_passes_give_the_cpus_proof_on_the_synthetic_models has been running for over 60 seconds
test the_tables_passes_give_the_cpus_proof_on_gpt2_at_16_and_16 ... ok
test the_tables_passes_give_the_cpus_proof_on_the_synthetic_models ... ok
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 226.37s
test every_kind_of_gpt2_and_of_the_synthetic_models_gives_the_rusts_terms ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
CHECK exit=0 wall_s=318
```

The full request (`full.txt`, `tensor card-prove` under `/usr/bin/time -v`):

```
RESULT card_witness T=1024 piece=28 part="the forward pass of crates/model" seconds=4.846
RESULT card_witness T=1024 piece=28 part="the cells and the products' outputs" seconds=23.263
RESULT card_witness T=1024 piece=28 part="the uses of the tables' rows" seconds=2.706
RESULT card_witness T=1024 piece=28 part="the table of exceptions" seconds=0.005
RESULT card_phase T=1024 piece=28 phase="commitment of the request" seconds=13.597
RESULT card_phase T=1024 piece=28 phase="the trees' leaves" seconds=0.733
RESULT card_phase T=1024 piece=28 phase="lookup arguments" seconds=5.709
RESULT card_phase T=1024 piece=28 phase="zero-checks" seconds=4.344
RESULT card_phase T=1024 piece=28 phase="products" seconds=4.615
RESULT card_phase T=1024 piece=28 phase="batching" seconds=3.422
RESULT card_phase T=1024 piece=28 phase="opening of the request" seconds=7.900
RESULT card_phase T=1024 piece=28 phase="opening of R" seconds=6.436
RESULT card_part T=1024 piece=28 part="lookup arguments: the sides' values" seconds=0.002
RESULT card_part T=1024 piece=28 part="zero-checks: the inputs laid out by the host" seconds=0.142
RESULT card_part T=1024 piece=28 part="zero-checks: the engine's pass" seconds=3.771
RESULT card_part T=1024 piece=28 part="zero-checks: the boxes' values" seconds=0.416
RESULT card_part T=1024 piece=28 part="zero-checks: the prover's own checks" seconds=0.001
RESULT card_host T=1024 piece=28 part="witness: cells to the card" seconds=1.619
RESULT card_host T=1024 piece=28 part="witness: inputs to the card" seconds=0.243
RESULT card_host T=1024 piece=28 part="witness: inputs laid out" seconds=0.113
RESULT card_host T=1024 piece=28 part="witness: counts merged" seconds=0.047
RESULT card_host T=1024 piece=28 part="trees" seconds=22.923
RESULT card_host T=1024 piece=28 part="inputs laid out" seconds=0.034
RESULT card_host T=1024 piece=28 part="inputs to the card" seconds=0.015
RESULT card_host T=1024 piece=28 part="the sides" seconds=0.001
RESULT card_host T=1024 piece=28 part="zero-checks: inputs laid out" seconds=0.142
RESULT card_host T=1024 piece=28 part="zero-checks: inputs to the card" seconds=0.168
RESULT card_host T=1024 piece=28 part="columns to the card" seconds=0.609
RESULT card_prove T=1024 P=512 R=512 piece=28 table=card lay=card profile=no recounted=0 card="NVIDIA L40S" card_memory_MB=47676 card_peak_MB=33417 threads=15 arguments=27 cut_sumchecks=1 R_values_s=1.341 witness_s=30.836 commit_R_s=19.688 proof_s=46.820 request_s=77.656 verify_native_s=0.251 proof_bytes=6295904 proof_sha256=ee299cfa756d05676930ed50d2b7f7633b2202dfbf79a218b7b2dcdf2fa06859 peak_rss_MB=39526.3
RESULT card_claim T=1024 piece=28 accepted=yes reply_equal_request=yes reply_tokens=512 outputs_equal_crates_model=yes R=96361072cd714a5d92d06515d21a634db86b13127fc73b3372464f015e687777 C=733e0561f29a842bf3ff640f3ac9fa328f695535458d152549c9dc5db489ad2f claim_bytes=4162 claim_sha256=7e53218f0efec1385ae9044d00ba3e3f39a27cc73b62df4955520cfa8c8fdec4
	Elapsed (wall clock) time (h:mm:ss or m:ss): 1:41.68
	Maximum resident set size (kbytes): 38599864
```

SP1's compressed proof of the whole request's verifier on the card (`sp1-full-N.txt`), and SP1's verifier on the
machine's CPU (`sp1-verify.txt`):

```
(sp1-full-1.txt)
RESULT card_sp1_client backend=cuda client_s=0.739
RESULT card_sp1_prove backend=cuda kind=compressed setup_s=14.245 prove_s=29.369 proof_bytes=1276835 proof_sha256=35b4ff76e2ae66e9269d365f01f0ff37e4a7ade1835915e58506c1a85279c590 public_values_bytes=4266 public_values_equal_claim_C_sizes=yes
	Elapsed (wall clock) time (h:mm:ss or m:ss): 0:44.74
	Maximum resident set size (kbytes): 188888
RESULT card_sp1_verify kind=compressed sp1_version=v6.1.0 vkey=0x000e8c89f9b29ef46ddac2e85668dff44158bdef5d6c76e3931bf43aa107d8a6 proof_bytes=1276835 proof_sha256=35b4ff76e2ae66e9269d365f01f0ff37e4a7ade1835915e58506c1a85279c590 verify_s=0.047 verdict=VERIFIED public_values_equal_claim_C_sizes=yes
```

## The laptop

The laptop's commands on the card's files, at the commit of the bundle:

```
$ crates/tensor-host/target/release/tensor model-root out/gpt2-int.bin
RESULT model_root R=96361072cd714a5d92d06515d21a634db86b13127fc73b3372464f015e687777 sha256=9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a file_bytes=128057104 elements=134217728 log_n=27 columns=8 values_s=0.211 commit_s=15.206 peak_rss_MB=5174.5 sizes=12,768,12,6,3072,50257,1024,22528,14
$ crates/tensor-host/target/release/tensor card-sp1-verify out/gpt2-int.bin out/m22/run-l40s/files/results/full.claim out/m22/run-l40s/files/results/full.proof out/m22/run-l40s/files/results/full.sp1
RESULT card_sp1_verify kind=compressed sp1_version=v6.1.0 vkey=0x000e8c89f9b29ef46ddac2e85668dff44158bdef5d6c76e3931bf43aa107d8a6 proof_bytes=1276835 proof_sha256=35b4ff76e2ae66e9269d365f01f0ff37e4a7ade1835915e58506c1a85279c590 verify_s=0.027 verdict=VERIFIED public_values_equal_claim_C_sizes=yes
$ crates/tensor-host/target/release/tensor model-guest out/gpt2-int.bin out/m22/run-l40s/files/results/full.claim out/m22/run-l40s/files/results/full.proof
RESULT model_guest T=1024 stop=0 stage="read" exit=0 cycles=1321 gas=4111 gas_of_stage=4111 poseidon2=0 sha_compress=1 public_values_bytes=0 wall_s=0.0
RESULT model_guest T=1024 stop=1 stage="claim" exit=0 cycles=17613265 gas=21331883 gas_of_stage=21327772 poseidon2=261 sha_compress=8 public_values_bytes=0 wall_s=0.3
RESULT model_guest T=1024 stop=2 stage="lookup arguments" exit=0 cycles=37483692 gas=41184210 gas_of_stage=19852327 poseidon2=37723 sha_compress=8 public_values_bytes=0 wall_s=0.6
RESULT model_guest T=1024 stop=3 stage="zero-checks" exit=0 cycles=70866028 gas=80419667 gas_of_stage=39235457 poseidon2=64047 sha_compress=8 public_values_bytes=0 wall_s=1.1
RESULT model_guest T=1024 stop=4 stage="products" exit=0 cycles=74916341 gas=84779417 gas_of_stage=4359750 poseidon2=68001 sha_compress=8 public_values_bytes=0 wall_s=1.2
RESULT model_guest T=1024 stop=5 stage="batching" exit=0 cycles=101056003 gas=113750961 gas_of_stage=28971544 poseidon2=68179 sha_compress=8 public_values_bytes=0 wall_s=1.6
RESULT model_guest T=1024 stop=6 stage="opening of the request" exit=0 cycles=117421085 gas=137640897 gas_of_stage=23889936 poseidon2=139553 sha_compress=10970 public_values_bytes=0 wall_s=2.0
RESULT model_guest T=1024 stop=7 stage="opening of R" exit=0 cycles=128804099 gas=150963988 gas_of_stage=13323091 poseidon2=210927 sha_compress=11848 public_values_bytes=4266 wall_s=2.2
RESULT model_guest public_values_bytes=4266 begin_with_claim=yes equal_claim_C_sizes=yes public_values=030000000200000096361072cd714a5d92d06515d21a634db86b13127fc73b3372464f015e6877770a000000696e74677074322d76310100000000020000d00100005267000054050000060100006e1b00007b010000a94400000b00000022010000bc9c00003c1800007b01000006010000831a00005f01000001010000140d00006c1900001e010000b7220000f8030000541200001f0100005f020000fd0300000d0000005f05000026020000881f000067140000a1020000310200009701000024030000e00200007b01000006010000289b00000b000000db0100006a02000006010000622e00005d0d0000ff010000890d0000a1020000540b000040040000251b000022010000d20900001303000006010000f54200000b0000002a770000de02000069600000220100005b0400005d860000900200007a050000571400000d0000001430000001010000ec5f0000910300001e010000f00b00001f0100000101000034060000fb0600000b000000ef02000006010000853500000b000000220100009f1000005e0200003d3b000049010000960d00007f0900000d000000ac0c0000fd3100001f01000001010000b2190000040100001e0100007c0600000b000000ef02000001010000326300001e0100004c2000000b00000022010000d0010000a80c0000591a00008c1b00003f010000670d0000241800001c010000b107000006010000bc050000101e00001c0100008e1300004901000006010000360500001e01000006010000660200000d000000226a0000fc010000f78500000601000025120000aa030000cb0400001302000046010000de0200001e010000970200003b1b000026020000785300000d000000a27300003f01000006010000cb1d0000c70600001e01000006010000aa1e0000e10100000f030000a70100001c01000020000000824200009a090000351e0000a00100001b0f000097020000bd180000a60100001202000057020000df7600001c010000aa0400000d0000007106000006010000bd180000de2900003f010000010100007a05000057020000df7600007b01000006010000e0020000911e00000b00000063040000ba0400001e0100000601000043a600002e07000006010000911e0000d3010000130b0000050200007d0600000b0000000b020000060100008242000075450000cc080000db01000006010000d4450000fc040000de11000001000000712d000059010000b10d00001c010000a116000006010000134f0000a5060000ad07000084a700000d0000006e010000280000007c0300000b0200002902000013020000d1010000dd1900000b000000000e0000a1020000ee0200009701000050080000760600000d0000006e0100002800000026020000060100003b2000001f01000068020000fd0300006a02000006010000000c0000ad6d00000b00000022010000c2020000460100003a010000cc010000b3020000b10d000001000000cb100000fb0a000007000000186a0000270a0000c6000000dc000000dc000000dc0000006b9100002f350000060100004c0600001e01000001010000470500001e0100004a0c00000b00000089010000e81900006302000006010000470500003e010000a51900000e0200003b3e0000c6000000dc000000dc000000dc0000006302000097010000e70e000019000000c6000000dc000000dc000000dc000000dc000000dc000000dc000000dc000000a105000091020000c6000000dc000000dc000000dc000000a80900001c03000091020000c6000000dc000000dc000000dc00000049010000c40700001f010000e70e000019000000c6000000dc000000dc000000dc000000dc000000dc000000dc000000dc000000a8090000ed3d0000c4070000c6000000dc000000dc000000dc000000a1050000e85600001c010000310900004901000006010000e2570000b01400001900000001010000612b00000b000000a0050000152b0000942d00000b000000010100007a050000270e0000f36b00000b000000de020000718d00000b0000002a1d00001f0100000101000006170000474d00000b00000001010000826d00005f01000080360000173500000b00000001010000cd020000f51700004c1800000b000000b6160000275f00000b00000092180000398900000b00000001010000870f00001e01000006010000484b00000b000000220100002a4f0000c11c00008901000013120000410100000b0000003a010000cc0200000d0e00001c010000f1040000eb0600000601000000170000ca0200009d2300009702000094120000ca0800003f010000e7a200000d0000002a120000950200001f010000a2020000431200009e020000750400000601000005050000220100000a090000730c00006e030000900700001f01000006010000241800000d000000ea03000006010000e30d000047080000ba250000000500001e0600003e0e0000a304000013030000ff01000082030000090800001f0100000101000095050000a4050000551400007bad00000d0000007f01000023160000f30300001f010000bc19000094440000a60100000601000061060000220100007c060000a6010000060100002c2400000d0000006a21000006010000080a00001e010000964c00000b000000e4010000ba04000009030000de0200000d0b0000af24000090020000771d00000b000000220100006301000001010000a00100000c0000009f2b0000e40100005a0a0000620700005b0400008e0d00002c03000006010000289b0000a80c0000ef150000a60100004c2000000d000000cf4100003a520000894b0000718d000092360000060100002915000063040000bc1700002201000076010000ef100000fe010000060100001a090000504e000046010000000200009913000006010000289b00000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000b00000022010000060100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000733e0561f29a842bf3ff640f3ac9fa328f695535458d152549c9dc5db489ad2f0c0000000000000000030000000000000c000000000000000600000000000000000c00000000000051c4000000000000000400000000000000580000000000000e00000000000000
```

## Time run: card-profile

`time-card-profile.txt`, `tensor card-prove` with the options `card profile` under `/usr/bin/time -v`:

```
RESULT card_witness T=1024 piece=28 part="the forward pass of crates/model" seconds=4.852
RESULT card_witness T=1024 piece=28 part="the cells and the products' outputs" seconds=23.102
RESULT card_witness T=1024 piece=28 part="the uses of the tables' rows" seconds=2.803
RESULT card_witness T=1024 piece=28 part="the table of exceptions" seconds=0.005
RESULT card_phase T=1024 piece=28 phase="commitment of the request" seconds=13.701
RESULT card_phase T=1024 piece=28 phase="the trees' leaves" seconds=0.786
RESULT card_phase T=1024 piece=28 phase="lookup arguments" seconds=6.147
RESULT card_phase T=1024 piece=28 phase="zero-checks" seconds=5.088
RESULT card_phase T=1024 piece=28 phase="products" seconds=4.598
RESULT card_phase T=1024 piece=28 phase="batching" seconds=3.978
RESULT card_phase T=1024 piece=28 phase="opening of the request" seconds=7.891
RESULT card_phase T=1024 piece=28 phase="opening of R" seconds=6.418
RESULT card_part T=1024 piece=28 part="lookup arguments: the sides' values" seconds=0.002
RESULT card_part T=1024 piece=28 part="zero-checks: the inputs laid out by the host" seconds=0.142
RESULT card_part T=1024 piece=28 part="zero-checks: the engine's pass" seconds=4.471
RESULT card_part T=1024 piece=28 part="zero-checks: the boxes' values" seconds=0.460
RESULT card_part T=1024 piece=28 part="zero-checks: the prover's own checks" seconds=0.001
RESULT card_host T=1024 piece=28 part="witness: cells to the card" seconds=1.675
RESULT card_host T=1024 piece=28 part="witness: inputs to the card" seconds=0.239
RESULT card_host T=1024 piece=28 part="witness: inputs laid out" seconds=0.112
RESULT card_host T=1024 piece=28 part="witness: counts merged" seconds=0.046
RESULT card_host T=1024 piece=28 part="trees" seconds=22.887
RESULT card_host T=1024 piece=28 part="inputs laid out" seconds=0.034
RESULT card_host T=1024 piece=28 part="inputs to the card" seconds=0.021
RESULT card_host T=1024 piece=28 part="the sides" seconds=0.001
RESULT card_host T=1024 piece=28 part="zero-checks: inputs laid out" seconds=0.142
RESULT card_host T=1024 piece=28 part="zero-checks: inputs to the card" seconds=0.161
RESULT card_host T=1024 piece=28 part="columns to the card" seconds=0.612
RESULT card_func T=1024 piece=28 scope="witness" func=alloc calls=25840 seconds=0.095
RESULT card_func T=1024 piece=28 scope="witness" func=free calls=16804 seconds=0.023
RESULT card_func T=1024 piece=28 scope="witness" func=put calls=9342 seconds=1.623
RESULT card_func T=1024 piece=28 scope="witness" func=get calls=1182 seconds=0.031
RESULT card_func T=1024 piece=28 scope="witness" func=narrow calls=9032 seconds=0.193
RESULT card_func T=1024 piece=28 scope="witness" func=gather_in calls=7460 seconds=0.298
RESULT card_func T=1024 piece=28 scope="witness" func=collect calls=197 seconds=0.398
RESULT card_func T=1024 piece=28 scope="witness" func=zero calls=985 seconds=0.007
RESULT card_func T=1024 piece=28 scope="commitment" func=alloc calls=8745 seconds=0.047
RESULT card_func T=1024 piece=28 scope="commitment" func=free calls=16846 seconds=0.029
RESULT card_func T=1024 piece=28 scope="commitment" func=put calls=2 seconds=0.000
RESULT card_func T=1024 piece=28 scope="commitment" func=get calls=1 seconds=0.505
RESULT card_func T=1024 piece=28 scope="commitment" func=widen calls=8312 seconds=0.110
RESULT card_func T=1024 piece=28 scope="commitment" func=narrow calls=211 seconds=0.092
RESULT card_func T=1024 piece=28 scope="commitment" func=encode calls=211 seconds=1.325
RESULT card_func T=1024 piece=28 scope="commitment" func=sha_init calls=1 seconds=0.003
RESULT card_func T=1024 piece=28 scope="commitment" func=sha_rows calls=27 seconds=0.159
RESULT card_func T=1024 piece=28 scope="commitment" func=zero calls=211 seconds=0.037
RESULT card_func T=1024 piece=28 scope="trees' leaves" func=alloc calls=7847 seconds=0.026
RESULT card_func T=1024 piece=28 scope="trees' leaves" func=free calls=7793 seconds=0.011
RESULT card_func T=1024 piece=28 scope="trees' leaves" func=put calls=2051 seconds=0.018
RESULT card_func T=1024 piece=28 scope="trees' leaves" func=fill2 calls=54 seconds=0.298
RESULT card_func T=1024 piece=28 scope="trees' leaves" func=leaves calls=199 seconds=0.251
RESULT card_func T=1024 piece=28 scope="trees' leaves" func=gather_in calls=5752 seconds=0.132
RESULT card_func T=1024 piece=28 scope="lookup arguments" func=alloc calls=52751 seconds=0.245
RESULT card_func T=1024 piece=28 scope="lookup arguments" func=free calls=52805 seconds=0.074
RESULT card_func T=1024 piece=28 scope="lookup arguments" func=get calls=8552 seconds=0.061
RESULT card_func T=1024 piece=28 scope="lookup arguments" func=fold calls=50495 seconds=2.646
RESULT card_func T=1024 piece=28 scope="lookup arguments" func=eq_table calls=752 seconds=0.213
RESULT card_func T=1024 piece=28 scope="lookup arguments" func=up calls=752 seconds=0.993
RESULT card_func T=1024 piece=28 scope="lookup arguments" func=gkr_round calls=10099 seconds=1.855
RESULT card_func T=1024 piece=28 scope="zero-checks" func=alloc calls=111792 seconds=0.153
RESULT card_func T=1024 piece=28 scope="zero-checks" func=free calls=111792 seconds=0.166
RESULT card_func T=1024 piece=28 scope="zero-checks" func=put calls=327 seconds=0.159
RESULT card_func T=1024 piece=28 scope="zero-checks" func=get calls=7992 seconds=0.055
RESULT card_func T=1024 piece=28 scope="zero-checks" func=fold calls=90194 seconds=0.918
RESULT card_func T=1024 piece=28 scope="zero-checks" func=fold_base calls=7664 seconds=0.208
RESULT card_func T=1024 piece=28 scope="zero-checks" func=eq_table calls=6141 seconds=0.245
RESULT card_func T=1024 piece=28 scope="zero-checks" func=product_round_base calls=5942 seconds=0.173
RESULT card_func T=1024 piece=28 scope="zero-checks" func=zero_round calls=3278 seconds=2.448
RESULT card_func T=1024 piece=28 scope="zero-checks" func=gather_in calls=7466 seconds=0.299
RESULT card_func T=1024 piece=28 scope="batching" func=alloc calls=6056 seconds=0.015
RESULT card_func T=1024 piece=28 scope="batching" func=free calls=6048 seconds=0.015
RESULT card_func T=1024 piece=28 scope="batching" func=put calls=8 seconds=0.047
RESULT card_func T=1024 piece=28 scope="batching" func=get calls=4 seconds=0.000
RESULT card_func T=1024 piece=28 scope="batching" func=copy calls=438 seconds=0.011
RESULT card_func T=1024 piece=28 scope="batching" func=fill2 calls=1497 seconds=0.120
RESULT card_func T=1024 piece=28 scope="batching" func=narrow calls=8 seconds=0.004
RESULT card_func T=1024 piece=28 scope="batching" func=fold calls=3269 seconds=0.454
RESULT card_func T=1024 piece=28 scope="batching" func=fold_base calls=1274 seconds=0.370
RESULT card_func T=1024 piece=28 scope="batching" func=add_eq calls=82434 seconds=2.018
RESULT card_func T=1024 piece=28 scope="batching" func=add_at calls=1312 seconds=0.008
RESULT card_func T=1024 piece=28 scope="batching" func=product_round calls=1107 seconds=0.194
RESULT card_func T=1024 piece=28 scope="batching" func=product_round_base calls=219 seconds=0.127
RESULT card_func T=1024 piece=28 scope="openings" func=alloc calls=152 seconds=0.000
RESULT card_func T=1024 piece=28 scope="openings" func=free calls=1086 seconds=0.002
RESULT card_func T=1024 piece=28 scope="openings" func=get calls=52 seconds=0.489
RESULT card_func T=1024 piece=28 scope="openings" func=fill2 calls=2 seconds=0.001
RESULT card_func T=1024 piece=28 scope="openings" func=fold calls=96 seconds=0.004
RESULT card_func T=1024 piece=28 scope="openings" func=eq_table calls=2 seconds=0.001
RESULT card_func T=1024 piece=28 scope="openings" func=product_round calls=48 seconds=0.005
RESULT card_func T=1024 piece=28 scope="openings" func=encode calls=219 seconds=1.374
RESULT card_func T=1024 piece=28 scope="openings" func=encode2 calls=2 seconds=0.030
RESULT card_func T=1024 piece=28 scope="openings" func=axpy_base calls=219 seconds=0.205
RESULT card_func T=1024 piece=28 scope="openings" func=fold_layer calls=48 seconds=0.013
RESULT card_func T=1024 piece=28 scope="openings" func=gather calls=219 seconds=0.006
RESULT card_prove T=1024 P=512 R=512 piece=28 table=card lay=card profile=yes recounted=0 card="NVIDIA L40S" card_memory_MB=47676 card_peak_MB=33417 threads=15 arguments=27 cut_sumchecks=1 R_values_s=1.360 witness_s=30.778 commit_R_s=19.715 proof_s=48.676 request_s=79.454 verify_native_s=0.251 proof_bytes=6295904 proof_sha256=ee299cfa756d05676930ed50d2b7f7633b2202dfbf79a218b7b2dcdf2fa06859 peak_rss_MB=39397.8
RESULT card_claim T=1024 piece=28 accepted=yes reply_equal_request=yes reply_tokens=512 outputs_equal_crates_model=yes R=96361072cd714a5d92d06515d21a634db86b13127fc73b3372464f015e687777 C=733e0561f29a842bf3ff640f3ac9fa328f695535458d152549c9dc5db489ad2f claim_bytes=4162 claim_sha256=7e53218f0efec1385ae9044d00ba3e3f39a27cc73b62df4955520cfa8c8fdec4
	Elapsed (wall clock) time (h:mm:ss or m:ss): 1:43.52
	Maximum resident set size (kbytes): 38474436
```

## Time run: host-profile

`time-host-profile.txt`, `tensor card-prove` with the options `host profile` under `/usr/bin/time -v`:

```
RESULT card_witness T=1024 piece=28 part="the forward pass of crates/model" seconds=4.856
RESULT card_witness T=1024 piece=28 part="the cells and the products' outputs" seconds=23.092
RESULT card_witness T=1024 piece=28 part="the uses of the tables' rows" seconds=101.224
RESULT card_witness T=1024 piece=28 part="the table of exceptions" seconds=0.005
RESULT card_phase T=1024 piece=28 phase="commitment of the request" seconds=30.480
RESULT card_phase T=1024 piece=28 phase="the trees' leaves" seconds=92.506
RESULT card_phase T=1024 piece=28 phase="lookup arguments" seconds=5.952
RESULT card_phase T=1024 piece=28 phase="zero-checks" seconds=116.275
RESULT card_phase T=1024 piece=28 phase="products" seconds=4.575
RESULT card_phase T=1024 piece=28 phase="batching" seconds=3.934
RESULT card_phase T=1024 piece=28 phase="opening of the request" seconds=7.904
RESULT card_phase T=1024 piece=28 phase="opening of R" seconds=6.432
RESULT card_part T=1024 piece=28 part="lookup arguments: the sides' values" seconds=0.002
RESULT card_part T=1024 piece=28 part="zero-checks: the inputs laid out by the host" seconds=99.952
RESULT card_part T=1024 piece=28 part="zero-checks: the engine's pass" seconds=9.095
RESULT card_part T=1024 piece=28 part="zero-checks: the boxes' values" seconds=7.211
RESULT card_part T=1024 piece=28 part="zero-checks: the prover's own checks" seconds=0.002
RESULT card_host T=1024 piece=28 part="columns made" seconds=14.010
RESULT card_host T=1024 piece=28 part="columns to the card" seconds=2.002
RESULT card_host T=1024 piece=28 part="trees" seconds=22.889
RESULT card_host T=1024 piece=28 part="inputs laid out" seconds=87.702
RESULT card_host T=1024 piece=28 part="inputs to the card" seconds=1.941
RESULT card_host T=1024 piece=28 part="the sides" seconds=0.001
RESULT card_host T=1024 piece=28 part="zero-checks: inputs laid out" seconds=99.952
RESULT card_host T=1024 piece=28 part="zero-checks: inputs to the card" seconds=2.338
RESULT card_func T=1024 piece=28 scope="commitment" func=alloc calls=431 seconds=0.069
RESULT card_func T=1024 piece=28 scope="commitment" func=free calls=220 seconds=0.001
RESULT card_func T=1024 piece=28 scope="commitment" func=put calls=211 seconds=1.226
RESULT card_func T=1024 piece=28 scope="commitment" func=get calls=1 seconds=0.496
RESULT card_func T=1024 piece=28 scope="commitment" func=narrow calls=211 seconds=0.098
RESULT card_func T=1024 piece=28 scope="commitment" func=encode calls=211 seconds=1.324
RESULT card_func T=1024 piece=28 scope="commitment" func=sha_init calls=1 seconds=0.004
RESULT card_func T=1024 piece=28 scope="commitment" func=sha_rows calls=27 seconds=0.159
RESULT card_func T=1024 piece=28 scope="trees' leaves" func=alloc calls=7847 seconds=0.040
RESULT card_func T=1024 piece=28 scope="trees' leaves" func=free calls=7793 seconds=0.009
RESULT card_func T=1024 piece=28 scope="trees' leaves" func=put calls=7803 seconds=1.911
RESULT card_func T=1024 piece=28 scope="trees' leaves" func=fill2 calls=54 seconds=0.298
RESULT card_func T=1024 piece=28 scope="trees' leaves" func=leaves calls=199 seconds=0.247
RESULT card_func T=1024 piece=28 scope="lookup arguments" func=alloc calls=52751 seconds=0.078
RESULT card_func T=1024 piece=28 scope="lookup arguments" func=free calls=52805 seconds=0.060
RESULT card_func T=1024 piece=28 scope="lookup arguments" func=get calls=8552 seconds=0.060
RESULT card_func T=1024 piece=28 scope="lookup arguments" func=fold calls=50495 seconds=2.643
RESULT card_func T=1024 piece=28 scope="lookup arguments" func=eq_table calls=752 seconds=0.213
RESULT card_func T=1024 piece=28 scope="lookup arguments" func=up calls=752 seconds=0.986
RESULT card_func T=1024 piece=28 scope="lookup arguments" func=gkr_round calls=10099 seconds=1.853
RESULT card_func T=1024 piece=28 scope="zero-checks" func=alloc calls=105721 seconds=0.122
RESULT card_func T=1024 piece=28 scope="zero-checks" func=free calls=105721 seconds=0.120
RESULT card_func T=1024 piece=28 scope="zero-checks" func=put calls=7664 seconds=2.313
RESULT card_func T=1024 piece=28 scope="zero-checks" func=get calls=7863 seconds=0.054
RESULT card_func T=1024 piece=28 scope="zero-checks" func=fold calls=90194 seconds=0.920
RESULT card_func T=1024 piece=28 scope="zero-checks" func=fold_base calls=7664 seconds=0.207
RESULT card_func T=1024 piece=28 scope="zero-checks" func=eq_table calls=199 seconds=0.024
RESULT card_func T=1024 piece=28 scope="zero-checks" func=zero_round calls=3278 seconds=2.649
RESULT card_func T=1024 piece=28 scope="batching" func=alloc calls=6056 seconds=0.013
RESULT card_func T=1024 piece=28 scope="batching" func=free calls=6048 seconds=0.012
RESULT card_func T=1024 piece=28 scope="batching" func=put calls=8 seconds=0.046
RESULT card_func T=1024 piece=28 scope="batching" func=get calls=4 seconds=0.000
RESULT card_func T=1024 piece=28 scope="batching" func=copy calls=438 seconds=0.011
RESULT card_func T=1024 piece=28 scope="batching" func=fill2 calls=1497 seconds=0.120
RESULT card_func T=1024 piece=28 scope="batching" func=narrow calls=8 seconds=0.004
RESULT card_func T=1024 piece=28 scope="batching" func=fold calls=3269 seconds=0.448
RESULT card_func T=1024 piece=28 scope="batching" func=fold_base calls=1274 seconds=0.337
RESULT card_func T=1024 piece=28 scope="batching" func=add_eq calls=82434 seconds=2.022
RESULT card_func T=1024 piece=28 scope="batching" func=add_at calls=1312 seconds=0.008
RESULT card_func T=1024 piece=28 scope="batching" func=product_round calls=1107 seconds=0.192
RESULT card_func T=1024 piece=28 scope="batching" func=product_round_base calls=219 seconds=0.127
RESULT card_func T=1024 piece=28 scope="openings" func=alloc calls=152 seconds=0.000
RESULT card_func T=1024 piece=28 scope="openings" func=free calls=371 seconds=0.001
RESULT card_func T=1024 piece=28 scope="openings" func=get calls=52 seconds=0.501
RESULT card_func T=1024 piece=28 scope="openings" func=fill2 calls=2 seconds=0.001
RESULT card_func T=1024 piece=28 scope="openings" func=fold calls=96 seconds=0.004
RESULT card_func T=1024 piece=28 scope="openings" func=eq_table calls=2 seconds=0.001
RESULT card_func T=1024 piece=28 scope="openings" func=product_round calls=48 seconds=0.005
RESULT card_func T=1024 piece=28 scope="openings" func=encode calls=219 seconds=1.374
RESULT card_func T=1024 piece=28 scope="openings" func=encode2 calls=2 seconds=0.030
RESULT card_func T=1024 piece=28 scope="openings" func=axpy_base calls=219 seconds=0.203
RESULT card_func T=1024 piece=28 scope="openings" func=fold_layer calls=48 seconds=0.013
RESULT card_func T=1024 piece=28 scope="openings" func=gather calls=219 seconds=0.006
RESULT card_prove T=1024 P=512 R=512 piece=28 table=card lay=host profile=yes recounted=0 card="NVIDIA L40S" card_memory_MB=47676 card_peak_MB=32883 threads=15 arguments=27 cut_sumchecks=1 R_values_s=1.351 witness_s=129.192 commit_R_s=19.836 proof_s=268.125 request_s=397.317 verify_native_s=0.250 proof_bytes=6295904 proof_sha256=ee299cfa756d05676930ed50d2b7f7633b2202dfbf79a218b7b2dcdf2fa06859 peak_rss_MB=41206.5
RESULT card_claim T=1024 piece=28 accepted=yes reply_equal_request=yes reply_tokens=512 outputs_equal_crates_model=yes R=96361072cd714a5d92d06515d21a634db86b13127fc73b3372464f015e687777 C=733e0561f29a842bf3ff640f3ac9fa328f695535458d152549c9dc5db489ad2f claim_bytes=4162 claim_sha256=7e53218f0efec1385ae9044d00ba3e3f39a27cc73b62df4955520cfa8c8fdec4
	Elapsed (wall clock) time (h:mm:ss or m:ss): 7:01.57
	Maximum resident set size (kbytes): 40240760
```

## Time run: host

`time-host.txt`, `tensor card-prove` with the options `host` under `/usr/bin/time -v`:

```
RESULT card_witness T=1024 piece=28 part="the forward pass of crates/model" seconds=4.858
RESULT card_witness T=1024 piece=28 part="the cells and the products' outputs" seconds=22.948
RESULT card_witness T=1024 piece=28 part="the uses of the tables' rows" seconds=101.314
RESULT card_witness T=1024 piece=28 part="the table of exceptions" seconds=0.004
RESULT card_phase T=1024 piece=28 phase="commitment of the request" seconds=29.563
RESULT card_phase T=1024 piece=28 phase="the trees' leaves" seconds=92.191
RESULT card_phase T=1024 piece=28 phase="lookup arguments" seconds=5.598
RESULT card_phase T=1024 piece=28 phase="zero-checks" seconds=115.598
RESULT card_phase T=1024 piece=28 phase="products" seconds=4.576
RESULT card_phase T=1024 piece=28 phase="batching" seconds=3.405
RESULT card_phase T=1024 piece=28 phase="opening of the request" seconds=7.901
RESULT card_phase T=1024 piece=28 phase="opening of R" seconds=6.431
RESULT card_part T=1024 piece=28 part="lookup arguments: the sides' values" seconds=0.002
RESULT card_part T=1024 piece=28 part="zero-checks: the inputs laid out by the host" seconds=100.020
RESULT card_part T=1024 piece=28 part="zero-checks: the engine's pass" seconds=8.445
RESULT card_part T=1024 piece=28 part="zero-checks: the boxes' values" seconds=7.116
RESULT card_part T=1024 piece=28 part="zero-checks: the prover's own checks" seconds=0.002
RESULT card_host T=1024 piece=28 part="columns made" seconds=14.333
RESULT card_host T=1024 piece=28 part="columns to the card" seconds=1.956
RESULT card_host T=1024 piece=28 part="trees" seconds=22.899
RESULT card_host T=1024 piece=28 part="inputs laid out" seconds=87.843
RESULT card_host T=1024 piece=28 part="inputs to the card" seconds=2.006
RESULT card_host T=1024 piece=28 part="the sides" seconds=0.001
RESULT card_host T=1024 piece=28 part="zero-checks: inputs laid out" seconds=100.020
RESULT card_host T=1024 piece=28 part="zero-checks: inputs to the card" seconds=2.304
RESULT card_prove T=1024 P=512 R=512 piece=28 table=card lay=host profile=no recounted=0 card="NVIDIA L40S" card_memory_MB=47676 card_peak_MB=32883 threads=15 arguments=27 cut_sumchecks=1 R_values_s=1.391 witness_s=129.143 commit_R_s=19.705 proof_s=265.331 request_s=394.475 verify_native_s=0.249 proof_bytes=6295904 proof_sha256=ee299cfa756d05676930ed50d2b7f7633b2202dfbf79a218b7b2dcdf2fa06859 peak_rss_MB=41067.7
RESULT card_claim T=1024 piece=28 accepted=yes reply_equal_request=yes reply_tokens=512 outputs_equal_crates_model=yes R=96361072cd714a5d92d06515d21a634db86b13127fc73b3372464f015e687777 C=733e0561f29a842bf3ff640f3ac9fa328f695535458d152549c9dc5db489ad2f claim_bytes=4162 claim_sha256=7e53218f0efec1385ae9044d00ba3e3f39a27cc73b62df4955520cfa8c8fdec4
	Elapsed (wall clock) time (h:mm:ss or m:ss): 6:58.75
	Maximum resident set size (kbytes): 40105212
```

## The runs' proofs

`times.txt`, each run's proof compared with the exit test's by `cmp`:

```
TIMES run=host same_bytes_as_full=yes
TIMES run=host-profile same_bytes_as_full=yes
TIMES run=card-profile same_bytes_as_full=yes
```

## The first machine: stopped at the card's check

The steps of its run as its log dates them (UTC), and the lines of its `check.txt`. No time of this machine is
used.

```
== 2026-12-08T18:18:31Z the bundle
commit: bb98b0f1104a812eefc6f8de6f89bc251883e0c5
== 2026-12-08T18:18:31Z the card
== 2026-12-08T18:19:09Z the CPUs and the memory
== 2026-12-08T18:19:09Z SP1's set-up and the control: SP1's smallest compressed proof, through the scripts of milestone M5
== 2026-12-08T18:23:18Z the build: the guest programs of the bundle, crates/tensor-host with the card's passes for sm_89
== 2026-12-08T18:25:44Z the card's check: its passes against the CPU prover, word for word
M20 GPU STOPPED: the card's passes did not give the CPU prover's proof (exit code 101): no time is taken (2026-12-08T18:30:03Z)
```

```
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test the_tables_passes_give_the_cpus_proof_on_gpt2_at_16_and_16 has been running for over 60 seconds
test the_tables_passes_give_the_cpus_proof_on_the_synthetic_models has been running for over 60 seconds
test the_tables_passes_give_the_cpus_proof_on_the_synthetic_models ... FAILED
test the_tables_passes_give_the_cpus_proof_on_gpt2_at_16_and_16 ... ok
---- the_tables_passes_give_the_cpus_proof_on_the_synthetic_models stdout ----
thread 'the_tables_passes_give_the_cpus_proof_on_the_synthetic_models' (45906) panicked at src/engine.rs:954:17:
prover: a round of a zero-check
test result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 169.63s
CHECK exit=101 wall_s=259
```

## The figures

`python3 -I model/m22_card.py`, on this record, at this milestone's commit:

```
== research/runs/M22-card.md: NVIDIA L40S, 15 CPUs (AMD EPYC-Genoa Processor); the card's check passed before any time was taken
   the exit test (the lookups' inputs laid out on the card, 0 domains counted again on the CPUs): the witness 30.836 s, the proof 46.820 s, SP1's compressed proof 29.369 s: 107.025 s (measured); the proof 6,295,904 bytes, the bytes of M20's proof (its SHA-256), accepted natively, SP1's proof VERIFIED on the card's machine and on the laptop; the card's peak 33,417 MB of 47,676 MB, the process's 39,526.3 MB
   the witness (measured): the forward pass of crates/model 4.846 s; the cells and the products' outputs 23.263 s; the uses of the tables' rows 2.706 s; the table of exceptions 0.005 s
   the proof by phase (measured): commitment of the request 13.597 s; the trees' leaves 0.733 s; lookup arguments 5.709 s; zero-checks 4.344 s; products 4.615 s; batching 3.422 s; opening of the request 7.900 s; opening of R 6.436 s
   the control: SP1's smallest compressed proof took 1.645 s on this machine, 1.024 times the 1.606 s of M12's third machine, whose serving time the multiple divides by (both measured; the multiple is not changed by it), and 0.920 times the 1.788 s of M16's L40S, whose units M16's projection takes
-- the request on this L40S: 107.025 s over 0.026460 GPU-seconds of serving (measured, M12's third machine, another machine with an L40S): 4,045 times serving (derived), within the goal of 10,000; M20's run, on another machine with an L40S: 438.555 s, 16,575 times; the controls 1.024 here and 0.999 there; this run's time is 0.244 of M20's (derived; two machines)
== the run card-profile (step 7, the same machine; its proof the exit test's byte for byte): the witness 30.778 s, the proof 48.676 s, together 79.454 s (measured); the card's peak 33,417 MB
   the witness: the forward pass of crates/model 4.852 s; the cells and the products' outputs 23.102 s; the uses of the tables' rows 2.803 s; the table of exceptions 0.005 s
   the proof by phase: commitment of the request 13.701 s; the trees' leaves 0.786 s; lookup arguments 6.147 s; zero-checks 5.088 s; products 4.598 s; batching 3.978 s; opening of the request 7.891 s; opening of R 6.418 s
   the host's parts the passes time apart: witness: cells to the card 1.675 s; witness: inputs to the card 0.239 s; witness: inputs laid out 0.112 s; witness: counts merged 0.046 s; trees 22.887 s; inputs laid out 0.034 s; inputs to the card 0.021 s; the sides 0.001 s; zero-checks: inputs laid out 0.142 s; zero-checks: inputs to the card 0.161 s; columns to the card 0.612 s
   the prover's parts: lookup arguments: the sides' values 0.002 s; zero-checks: the inputs laid out by the host 0.142 s; zero-checks: the engine's pass 4.471 s; zero-checks: the boxes' values 0.460 s; zero-checks: the prover's own checks 0.001 s
   each phase split (the card's work and the moving measured, each function waited to its end; the host's work the rest of the phase, derived):
   | Phase | Seconds | The card's work | Moving | The host's work | The functions, most time first |
   |---|---|---|---|---|---|
   | witness | 30.778 | 0.889 | 1.779 | 28.110 | put 1.62 s (9,342); collect 0.40 s (197); gather_in 0.30 s (7,460); narrow 0.19 s (9,032); alloc 0.10 s (25,840); get 0.03 s (1,182) |
   | commitment | 13.701 | 1.689 | 0.618 | 11.394 | encode 1.32 s (211); get 0.51 s (1); sha_rows 0.16 s (27); widen 0.11 s (8,312); narrow 0.09 s (211); alloc 0.05 s (8,745) |
   | trees' leaves | 0.786 | 0.681 | 0.055 | 0.050 | fill2 0.30 s (54); leaves 0.25 s (199); gather_in 0.13 s (5,752); alloc 0.03 s (7,847); put 0.02 s (2,051); free 0.01 s (7,793) |
   | lookup arguments | 6.147 | 5.707 | 0.380 | 0.060 | fold 2.65 s (50,495); gkr_round 1.85 s (10,099); up 0.99 s (752); alloc 0.24 s (52,751); eq_table 0.21 s (752); free 0.07 s (52,805) |
   | zero-checks | 5.088 | 4.291 | 0.533 | 0.264 | zero_round 2.45 s (3,278); fold 0.92 s (90,194); gather_in 0.30 s (7,466); eq_table 0.24 s (6,141); fold_base 0.21 s (7,664); product_round_base 0.17 s (5,942) |
   | batching | 3.978 | 3.295 | 0.088 | 0.595 | add_eq 2.02 s (82,434); fold 0.45 s (3,269); fold_base 0.37 s (1,274); product_round 0.19 s (1,107); product_round_base 0.13 s (219); fill2 0.12 s (1,497) |
   | openings | 14.309 | 1.639 | 0.491 | 12.179 | encode 1.37 s (219); get 0.49 s (52); axpy_base 0.20 s (219); encode2 0.03 s (2); fold_layer 0.01 s (48); gather 0.01 s (219) |
   | products | 4.598 | 0.000 | 0.000 | 4.598 | no call of the table |
   in all 79.454 s: the card's work 18.191 s (22.9 %), moving 3.944 s (5.0 %), the host's work 57.250 s (72.1 %) (derived)
   the zero-checks in this run: 5.088 s, of which the card's work 4.291 s, moving 0.533 s and the host's work 0.264 s (5.2 %); the prover's parts above name the host's
== the run host-profile (step 7, the same machine; its proof the exit test's byte for byte): the witness 129.192 s, the proof 268.125 s, together 397.317 s (measured); the card's peak 32,883 MB
   the witness: the forward pass of crates/model 4.856 s; the cells and the products' outputs 23.092 s; the uses of the tables' rows 101.224 s; the table of exceptions 0.005 s
   the proof by phase: commitment of the request 30.480 s; the trees' leaves 92.506 s; lookup arguments 5.952 s; zero-checks 116.275 s; products 4.575 s; batching 3.934 s; opening of the request 7.904 s; opening of R 6.432 s
   the host's parts the passes time apart: columns made 14.010 s; columns to the card 2.002 s; trees 22.889 s; inputs laid out 87.702 s; inputs to the card 1.941 s; the sides 0.001 s; zero-checks: inputs laid out 99.952 s; zero-checks: inputs to the card 2.338 s
   the prover's parts: lookup arguments: the sides' values 0.002 s; zero-checks: the inputs laid out by the host 99.952 s; zero-checks: the engine's pass 9.095 s; zero-checks: the boxes' values 7.211 s; zero-checks: the prover's own checks 0.002 s
   each phase split (the card's work and the moving measured, each function waited to its end; the host's work the rest of the phase, derived):
   | Phase | Seconds | The card's work | Moving | The host's work | The functions, most time first |
   |---|---|---|---|---|---|
   | witness | 129.192 | 0.000 | 0.000 | 129.192 |  |
   | commitment | 30.480 | 1.585 | 1.792 | 27.103 | encode 1.32 s (211); put 1.23 s (211); get 0.50 s (1); sha_rows 0.16 s (27); narrow 0.10 s (211); alloc 0.07 s (431) |
   | trees' leaves | 92.506 | 0.545 | 1.960 | 90.001 | put 1.91 s (7,803); fill2 0.30 s (54); leaves 0.25 s (199); alloc 0.04 s (7,847); free 0.01 s (7,793) |
   | lookup arguments | 5.952 | 5.695 | 0.198 | 0.059 | fold 2.64 s (50,495); gkr_round 1.85 s (10,099); up 0.99 s (752); eq_table 0.21 s (752); alloc 0.08 s (52,751); free 0.06 s (52,805) |
   | zero-checks | 116.275 | 3.800 | 2.609 | 109.866 | zero_round 2.65 s (3,278); put 2.31 s (7,664); fold 0.92 s (90,194); fold_base 0.21 s (7,664); alloc 0.12 s (105,721); free 0.12 s (105,721) |
   | batching | 3.934 | 3.258 | 0.082 | 0.594 | add_eq 2.02 s (82,434); fold 0.45 s (3,269); fold_base 0.34 s (1,274); product_round 0.19 s (1,107); product_round_base 0.13 s (219); fill2 0.12 s (1,497) |
   | openings | 14.336 | 1.637 | 0.502 | 12.197 | encode 1.37 s (219); get 0.50 s (52); axpy_base 0.20 s (219); encode2 0.03 s (2); fold_layer 0.01 s (48); gather 0.01 s (219) |
   | products | 4.575 | 0.000 | 0.000 | 4.575 | no call of the table |
   in all 397.317 s: the card's work 16.520 s (4.2 %), moving 7.143 s (1.8 %), the host's work 373.587 s (94.0 %) (derived)
   the zero-checks in this run: 116.275 s, of which the card's work 3.800 s, moving 2.609 s and the host's work 109.866 s (94.5 %); the prover's parts above name the host's
== the run host (step 7, the same machine; its proof the exit test's byte for byte): the witness 129.143 s, the proof 265.331 s, together 394.475 s (measured); the card's peak 32,883 MB
   the witness: the forward pass of crates/model 4.858 s; the cells and the products' outputs 22.948 s; the uses of the tables' rows 101.314 s; the table of exceptions 0.004 s
   the proof by phase: commitment of the request 29.563 s; the trees' leaves 92.191 s; lookup arguments 5.598 s; zero-checks 115.598 s; products 4.576 s; batching 3.405 s; opening of the request 7.901 s; opening of R 6.431 s
   the host's parts the passes time apart: columns made 14.333 s; columns to the card 1.956 s; trees 22.899 s; inputs laid out 87.843 s; inputs to the card 2.006 s; the sides 0.001 s; zero-checks: inputs laid out 100.020 s; zero-checks: inputs to the card 2.304 s
   the prover's parts: lookup arguments: the sides' values 0.002 s; zero-checks: the inputs laid out by the host 100.020 s; zero-checks: the engine's pass 8.445 s; zero-checks: the boxes' values 7.116 s; zero-checks: the prover's own checks 0.002 s
-- on one machine, the witness and the proof: the run host-profile 397.317 s, the run card-profile 79.454 s, 0.200 of it (derived)
-- on one machine, the witness and the proof: the run host 394.475 s, the exit test 77.656 s, 0.197 of it (derived); with SP1's step as the exit test measured it, the host's way would be 16,019 times serving and the exit test is 4,045
== B's stop rule (D-025), GPT-2 124M over 20,000 times serving on every card timed: not met on this L40S (4,045 times)
== the arithmetic of 8 Dec's plan (projected): M16's projection of the tensor proof, one tree a lookup argument (model/m16_cards.py; the work its bench did not time at the serving run's share of a card's peak rates, an assumption and not a bound), with SP1's step as M20 and M21 measured it: the L40S: 15.57 s projected and 43.179 s measured over 0.026460 GPU-seconds of serving, 2,220 times; the H200: 13.33 s projected and 41.334 s measured over 0.010218 GPU-seconds of serving, 5,350 times. The L40S's serving time is of M12's third machine (measured, another machine); the H200's is the benchmark's (asserted), with no control
== GPU-hours of items 16 to 19 (derived from the records' MACHINE lines: each machine from its creation to its release, as the laptop's clock read them; not a billed figure): NVIDIA L40S 0.276 (stopped-at-the-check, research/runs/M22-card.md); NVIDIA L40S 0.599 (card1, research/runs/M22-card.md); in all 0.875 of the cap of 4
```
