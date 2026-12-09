# Record of milestone M26: the Merkle trees and the witness's products faster on the CPUs, on one L40S

**State, 9 Dec 2026: done, on one rented L40S.** Milestone M26 is the first part of roadmap item 20
([`../../plan/ROADMAP.md`](../../plan/ROADMAP.md); the plan is section 14 of
[`../../docs/07-stage4-build-b.md`](../../docs/07-stage4-build-b.md)). Milestone M23 proved GPT-2 124M's full request
`tests/requests/gpt2-512x512.txt`, 512 + 512 tokens, with build B on one L40S in 77.656 s, and left four parts to
the machine's CPUs: the Merkle trees, the witness's cells, the forward pass and the products' sumchecks. This
milestone shortens two of them on the CPUs, without changing a byte of the proof: the trees are made with SP1's
permutation applied to several states in one call, and the witness's matrix products go through `crates/model`'s
32-bit rows. Its exit: the request proved so on one L40S, and on the same machine once more with the trees made a
state at a time, the two proofs the same bytes. The same build on one H200 is in [`M26-h200.md`](M26-h200.md).

GPU-hours: 0.329 for this record's machine (derived, the MACHINE line below), of the maintainer's ceiling of 3 for
item 20; `model/m26_card.py` gives the item's together. Only GPT-2 124M. No rental provider is named here and no
price is given (D-014).

No security claim is made for anything in this record. VERIFIED means that SP1's verifier accepts the proof for the
program it names and that the public values are the claim, C and the model's sizes. Nothing here says that the tensor
proof, a digest or a check is sound or secure, and no parameter is claimed to give any level of security. The card's
times are set beside serving on a card of the same model only, and beside no other system.

Every number below is graded:
- **measured**, with its command in the sections after the summary;
- **derived** by `model/m26_card.py` from the RESULT lines of this record and of `M22-card.md`, with the serving
  time of M12's third machine (measured, another machine with an L40S) and SP1's smallest proof on each machine
  (measured).

Words used below. A **Merkle tree** is the tree of digests over a commitment's rows or over a folded vector, each
digest made by SP1's Poseidon2 permutation. A **state** is the 16 field elements one call of the permutation
changes. **Many states to a call** is the permutation applied to several states at once through the vector
instructions of the machine's CPU (here 16 states); **a state at a time** is the way of milestones M20 to M25. The
**witness** is every value the proof is about, computed before the proof; its **cells** are the committed values,
and its **parts** are the embedding, the twelve blocks and the head, which run beside one another.

## What was found

**The exit test** (measured on one L40S, 15 CPUs; the sums, the ratios and the multiples derived):

| GPT-2 124M's full request, one request proved alone | M23 (another machine with an L40S) | M26 | M26 over M23 |
|---|---|---|---|
| The witness | 30.836 s | 24.531 s | 0.796 |
| The proof | 46.820 s | 28.483 s | 0.608 |
| The witness and the proof | 77.656 s | 53.014 s | 0.683 |
| SP1's compressed proof of the guest's run | 29.369 s | 28.420 s | 0.968 |
| In all | 107.025 s | 81.434 s | 0.761 |
| Over the serving time of M12's third machine, 0.026460 GPU-seconds | 4,045 times | 3,078 times | |
| The control: SP1's smallest compressed proof | 1.645 s | 1.594 s | 0.969 |

- **3,078 times serving on this L40S, where M23's run was at 4,045** (derived). The serving time is that of M12's
  third machine, another machine with an L40S, and the two exit tests are of two machines: SP1's smallest proof
  took 0.969 times M23's machine's here. The run `single` below sets the trees' two ways on one machine.
- **The tensor proof is M20's file, byte for byte** (6,295,904 bytes, SHA-256 `ee299cfa…6859`), accepted natively;
  SP1's compressed proof of the guest's run is VERIFIED on the card's machine and on the laptop. The guest program
  is M24's (SHA-256 `aecc1086…1371`).

**The trees, on one machine** (measured; the ratio derived). After the exit test the same machine proved the request
again with the trees made a state at a time (the run `single`), the proof the same bytes:

| On this L40S | A state at a time | 16 states a call | Ratio |
|---|---|---|---|
| The Merkle trees | 15.431 s | 5.120 s | 0.332 |
| The witness and the proof | 63.435 s | 53.014 s | 0.836 |

Of the 10.421 s the request lost, 10.311 s are the trees'.

**Part by part, beside M23's exit test** (measured; two machines, the control above; the last column derived):

| Part | M23 | M26 | M26 over M23 |
|---|---|---|---|
| Witness: the forward pass of `crates/model` | 4.846 s | 1.585 s | 0.327 |
| Witness: the cells and the products' outputs | 23.263 s | 20.174 s | 0.867 |
| Witness: the uses of the tables' rows | 2.706 s | 2.748 s | 1.016 |
| Proof: commitment of the request | 13.597 s | 4.807 s | 0.354 |
| Proof: the trees' leaves | 0.733 s | 0.733 s | 1.000 |
| Proof: lookup arguments | 5.709 s | 5.702 s | 0.999 |
| Proof: zero-checks | 4.344 s | 4.402 s | 1.013 |
| Proof: products | 4.615 s | 3.982 s | 0.863 |
| Proof: batching | 3.422 s | 3.415 s | 0.998 |
| Proof: opening of the request | 7.900 s | 3.419 s | 0.433 |
| Proof: opening of R | 6.436 s | 1.951 s | 0.303 |

- **The parts that hold a tree lost most**: the commitment and the two openings.
- **The forward pass took a third of its time.** Its code is `crates/model`'s, unchanged; the build is now for the
  machine's own CPU (`-C target-cpu=native`, the record's line BUILD). What the flag gave and what the code gave
  were not timed apart, but for the trees.
- **The cells lost little: 20.174 s.** The witness's products were about four tenths of the samples of a profile
  on the laptop; on the card's machine the cells' time is elsewhere, as the next table shows.
- The parts that are the card's (the lookup arguments, the zero-checks, the batching) took what they took.

**The parts of the witness's cells** (measured, each from its start to its end beside the others; the sum and the
difference derived):

| The cells and the products' outputs | Seconds |
|---|---|
| The longest part (the head) | 6.257 |
| A block, the shortest to the longest | 3.699 to 5.838 |
| The embedding | 0.181 |
| The sum of the 14 parts, on 15 CPUs | 69.151 |
| The whole | 20.174 |
| The whole less its longest part: before the parts start and after the last ends | 13.917 |

- **Two thirds of the cells' time is outside the parts.** The parts run beside one another and the longest ends
  after 6.257 s; the other 13.917 s are the witness's memory being made before them and what follows them.
  Milestone M27 takes this up ([`M27-card.md`](M27-card.md)).

**What is still the CPUs' alone** (measured; the sum derived): the Merkle trees 5.120 s, the forward pass 1.585 s,
the cells 20.174 s, the products' sumchecks 3.982 s: 30.861 s of the request's 53.014 s. SP1's step is 34.9 % of the
exit test's 81.434 s, the witness 30.1 % and the proof 35.0 % (derived).

**B's stop rule** (D-025: GPT-2 124M over 20,000 times serving on every card timed) is not met on this L40S.

## What was not measured, and what is left open

- **One proof of each kind.** The exit test and the run `single` were each made once; no spread is known.
- **The flag and the code apart.** The build for the machine's own CPU and the changes to the witness's products
  came in one build; only the trees have their own run.
- **SP1's permutation alone.** How much of the trees' 5.120 s is the permutation and how much the moving of states
  into and out of its packed form was not timed on this machine.
- **No profile of the card's table** in this record: the split of each phase into the card's work, the moving and
  the host's work is `M22-card.md`'s.
- **The products' sumchecks, the cells on the card, fewer lookup arguments** were not tried.
- **The tamper cases** are those of milestone M24's record, on M18's request at a piece of 2^22: they say nothing
  about changes that were not tried, and none was tried on this card's proof.
- **No security claim**, as above.

## What was built

| Part | Where | What it is |
|---|---|---|
| A permutation of many states | `crates/tensor/prove/src/merkle.rs` (`Many`, `Tree::new_many`, `pair_tree_many`, `leaves_of_states_many`), `crates/tensor/model-prove/src/commit.rs` (`tree_of_states_many`) | the trees made with a function that applies the permutation to a slice of states in one call; their digests are those of the trees made a state at a time (`crates/tensor/prove/tests/trees.rs`) |
| SP1's permutation on packed states | `crates/tensor-host/src/lib.rs` (`native_many`) | that function for SP1's Poseidon2, through the packed form of SP1's field: SP1's code and SP1's constants (`research/evidence/sp1-findings.md`, H24), held to the permutation of one state by `crates/tensor-host/tests/many.rs` |
| The engine's trees | `crates/tensor-card/src/engine.rs` (`CardEngine::trees_with`) | the commitment's tree and the openings' trees through such a function |
| The witness's products | `crates/tensor/model-prove/src/witness.rs` | a product's rows through `crates/model`'s `linear_rows` and `dot` where 32 bits hold the sums, in 64 bits otherwise; the same integers |
| The place of a cell | `crates/tensor/model-prove/src/store.rs` (`Locator`) | a box's runs kept beside the box |
| The commands | `crates/tensor-host/src/card.rs`, `model.rs` | `tensor card-prove ... [single]`, its lines `card_trees` and `card_witness_part`; `tensor model-witness` |
| The kit | `scripts/m20-gpu.sh` (the build's flag; `--trees`), `tests/m20/test_scripts.py`, `model/m26_card.py`, `tests/stage4/test_m26_card.py` | the build for the machine's own CPU; after the exit test, the request proved once more with `single`, its proof compared with the exit test's byte for byte; the figures |

The card's check holds both ways of making a tree to the CPU prover's proof, word for word
(`crates/tensor-card/tests/engine.rs`). No guest program changed, and neither recorded program: the machine builds no
guest, so the build's flag reaches none.

## How to read it

- The lines under `## Card 1: NVIDIA L40S` are those the card's run saved (`scripts/m20-gpu.sh`, its results'
  files), copied without change but for the machine's paths; those under `## The laptop` are the laptop's commands on
  the card's files; `## Time run: single` holds the lines of the run of step 7. `RESULT card_trees` gives the states
  a call of the trees' permutation took (0: a state at a time); `RESULT card_witness_part` the time of one part of
  the cells. `model/m26_card.py` reads all of them and refuses a record whose figures do not hold together
  (`tests/stage4/test_m26_card.py`).
- The MACHINE line is the laptop's clock at the machine's creation and at its release.

## How it was run

- **The code.** Commit `b1eeef2`. On the laptop `scripts/m20-bundle.sh` ran `scripts/m20-local.sh`, which passed,
  then the machine's build from the bundle's archive alone, and wrote `out/m20/m20-bundle.tar`: 152,074,240 bytes,
  SHA-256 `8157f0d0570e12091302b35ed2113a6cd1596252f2d968a70ac4a10d405050a1`, compared on the machine before any
  step.
- **The machine.** A rented virtual machine with one L40S, 16 CPUs (AMD EPYC-Genoa) of which the run took 15, 94 GiB
  of memory and 200 GiB of disk, with Ubuntu 24.04, NVIDIA's driver 570 and CUDA 12.8. Before the bundle was copied
  to it, commands outside this repository checked the card and its compute capability, nvcc, the CPUs, the memory,
  the disk, and that the hosts M5's set-up downloads from answered. The run started with:

  ```
  cd ~ && tar xf m20-bundle.tar && cd m20-bundle
  export PATH=/usr/local/cuda/bin:$PATH
  bash m20-gpu.sh --trees
  ```

  `scripts/m20-gpu.sh` ran each step its header describes, as for M20, the build with
  `RUSTFLAGS="-C target-cpu=native"`; then step 7 with one run: the request proved once more under `taskset` on the
  same 15 CPUs and `/usr/bin/time -v`, with the option `single`, its proof compared with the exit test's by `cmp`.
  The control, SP1's smallest compressed proof, is built by M5's scripts without the flag, as on every machine
  before. The laptop copied `m20-results.tar` after each step and, once the log's last line was `M20 GPU DONE`, the
  results and `m20-gpu.log`, then released the machine.
- **The laptop's commands** ran with `tensor` built at the bundle's commit with the feature `card-host`.
- Nothing of the rental but its GPU-hours is in this record (D-014).

## The machines

One line a rented machine: the laptop's clock (UTC) when the command that created it was sent, and once the command
that released it had returned. `model/m26_card.py` derives the GPU-hours of item 20 from these lines and those of
the item's other records: 0.329 here, of the ceiling of 3 that the maintainer set (derived; not a billed figure).

```
MACHINE card="NVIDIA L40S" created=2026-12-08T23:36:08Z released=2026-12-08T23:55:51Z run=card1
```

## Card 1: NVIDIA L40S

The steps of the run as its log `m20-gpu.log` dates them (UTC):

```
== 2026-12-08T23:38:29Z the bundle
commit: b1eeef20d210c3f5b3c6ea5df0748b1414d2eb7b
== 2026-12-08T23:38:29Z the card
== 2026-12-08T23:39:07Z the CPUs and the memory
== 2026-12-08T23:39:08Z SP1's set-up and the control: SP1's smallest compressed proof, through the scripts of milestone M5
== 2026-12-08T23:43:12Z the build: the guest programs of the bundle, crates/tensor-host with the card's passes for sm_89
== 2026-12-08T23:45:33Z the card's check: its passes against the CPU prover, word for word
== 2026-12-08T23:50:48Z the full request at a piece of 2^28, the card's passes, 15 CPUs
== 2026-12-08T23:52:01Z SP1's compressed proof of the whole request's verifier, on the card
== 2026-12-08T23:52:45Z SP1's verifier on this machine's CPU
== 2026-12-08T23:52:47Z the full request proved again, each proof held to the exit test's: single
M20 GPU DONE (2026-12-08T23:54:12Z)
```

The machine's `card.txt`, `cpus.txt`, `nvcc.txt`, `build.txt` and `model-program.txt`:

```
name, compute_cap, memory.total [MiB], driver_version, clocks.max.sm [MHz], clocks.max.memory [MHz], power.limit [W], pcie.link.gen.max, pcie.link.width.max
NVIDIA L40S, 8.9, 46068 MiB, 570.211.01, 2520 MHz, 9001 MHz, 350.00 W, 4, 16
CPUS n=15 list=0,1,2,3,4,5,6,7,8,9,10,11,12,13,14 allowed=16 model="AMD EPYC-Genoa Processor" memory_kib=98873380
DISK free_kib=180001572
Cuda compilation tools, release 12.8, V12.8.93
Build cuda_12.8.r12.8/compiler.35583870_0
NVCC card.cu sm_89 built in 37 s
cargo 1.99.0 (5f94df478 2026-08-27)
rustc 1.99.0 (b940084d7 2026-09-28)
BUILD sm_89 build_s=140 tensor_sha256=89d9f1a09fe4b879af7953c0bc28e0d8bb516ed669caee98e0d12790b954bebe rustflags="-C target-cpu=native"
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
RESULT prove prover=cuda kind=compressed mode=checked prompt=4 reply=5 weights_bytes=5944 hints_bytes=8144 cycles=not-counted gas=not-counted client_s=0.635 setup_s=14.070 prove_s=1.594 sp1_verify_s=0.048 peak_rss_bytes=40660992 gpu_server_peak_rss_bytes=12489060352 proof_bytes=1272703 public_values_bytes=134 vkey=0x00367bc866312a25d0d138a577695815130880f4ba811b03f1c12ae7b6dada82 requests=1
VERIFIED
CONTAINER proof=smallest samples=3 mean_cpus=1.25 periods=0 throttled_periods=0 throttled_s=0.000
GPU RUN DONE: 1 proof(s) made and verified, 21 s
```

The card's check (`check.txt`), its passes against the CPU prover:

```
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test the_tables_passes_give_the_cpus_proof_on_gpt2_at_16_and_16 has been running for over 60 seconds
test the_tables_passes_give_the_cpus_proof_on_the_synthetic_models has been running for over 60 seconds
test the_tables_passes_give_the_cpus_proof_on_gpt2_at_16_and_16 ... ok
test the_tables_passes_give_the_cpus_proof_on_the_synthetic_models ... ok
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 225.02s
test every_kind_of_gpt2_and_of_the_synthetic_models_gives_the_rusts_terms ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
CHECK exit=0 wall_s=315
```

The full request (`full.txt`, `tensor card-prove` under `/usr/bin/time -v`):

```
RESULT card_witness T=1024 piece=28 part="the forward pass of crates/model" seconds=1.585
RESULT card_witness T=1024 piece=28 part="the cells and the products' outputs" seconds=20.174
RESULT card_witness T=1024 piece=28 part="the uses of the tables' rows" seconds=2.748
RESULT card_witness T=1024 piece=28 part="the table of exceptions" seconds=0.005
RESULT card_witness_part T=1024 piece=28 part="the embedding" seconds=0.181
RESULT card_witness_part T=1024 piece=28 part="block 0" seconds=5.348
RESULT card_witness_part T=1024 piece=28 part="block 1" seconds=5.353
RESULT card_witness_part T=1024 piece=28 part="block 2" seconds=4.434
RESULT card_witness_part T=1024 piece=28 part="block 3" seconds=5.533
RESULT card_witness_part T=1024 piece=28 part="block 4" seconds=5.834
RESULT card_witness_part T=1024 piece=28 part="block 5" seconds=5.838
RESULT card_witness_part T=1024 piece=28 part="block 6" seconds=3.699
RESULT card_witness_part T=1024 piece=28 part="block 7" seconds=5.548
RESULT card_witness_part T=1024 piece=28 part="block 8" seconds=4.228
RESULT card_witness_part T=1024 piece=28 part="block 9" seconds=5.531
RESULT card_witness_part T=1024 piece=28 part="block 10" seconds=5.837
RESULT card_witness_part T=1024 piece=28 part="block 11" seconds=5.530
RESULT card_witness_part T=1024 piece=28 part="the head" seconds=6.257
RESULT card_trees T=1024 piece=28 states_a_call=16
RESULT card_phase T=1024 piece=28 phase="commitment of the request" seconds=4.807
RESULT card_phase T=1024 piece=28 phase="the trees' leaves" seconds=0.733
RESULT card_phase T=1024 piece=28 phase="lookup arguments" seconds=5.702
RESULT card_phase T=1024 piece=28 phase="zero-checks" seconds=4.402
RESULT card_phase T=1024 piece=28 phase="products" seconds=3.982
RESULT card_phase T=1024 piece=28 phase="batching" seconds=3.415
RESULT card_phase T=1024 piece=28 phase="opening of the request" seconds=3.419
RESULT card_phase T=1024 piece=28 phase="opening of R" seconds=1.951
RESULT card_part T=1024 piece=28 part="lookup arguments: the sides' values" seconds=0.002
RESULT card_part T=1024 piece=28 part="zero-checks: the inputs laid out by the host" seconds=0.193
RESULT card_part T=1024 piece=28 part="zero-checks: the engine's pass" seconds=3.790
RESULT card_part T=1024 piece=28 part="zero-checks: the boxes' values" seconds=0.407
RESULT card_part T=1024 piece=28 part="zero-checks: the prover's own checks" seconds=0.001
RESULT card_host T=1024 piece=28 part="witness: cells to the card" seconds=1.615
RESULT card_host T=1024 piece=28 part="witness: inputs to the card" seconds=0.243
RESULT card_host T=1024 piece=28 part="witness: inputs laid out" seconds=0.163
RESULT card_host T=1024 piece=28 part="witness: counts merged" seconds=0.045
RESULT card_host T=1024 piece=28 part="trees" seconds=5.120
RESULT card_host T=1024 piece=28 part="inputs laid out" seconds=0.044
RESULT card_host T=1024 piece=28 part="inputs to the card" seconds=0.015
RESULT card_host T=1024 piece=28 part="the sides" seconds=0.001
RESULT card_host T=1024 piece=28 part="zero-checks: inputs laid out" seconds=0.193
RESULT card_host T=1024 piece=28 part="zero-checks: inputs to the card" seconds=0.167
RESULT card_host T=1024 piece=28 part="columns to the card" seconds=0.610
RESULT card_prove T=1024 P=512 R=512 piece=28 table=card lay=card profile=no recounted=0 card="NVIDIA L40S" card_memory_MB=47676 card_peak_MB=33417 threads=15 arguments=27 cut_sumchecks=1 R_values_s=1.227 witness_s=24.531 commit_R_s=15.771 proof_s=28.483 request_s=53.014 verify_native_s=0.223 proof_bytes=6295904 proof_sha256=ee299cfa756d05676930ed50d2b7f7633b2202dfbf79a218b7b2dcdf2fa06859 peak_rss_MB=39723.4
RESULT card_claim T=1024 piece=28 accepted=yes reply_equal_request=yes reply_tokens=512 outputs_equal_crates_model=yes R=96361072cd714a5d92d06515d21a634db86b13127fc73b3372464f015e687777 C=733e0561f29a842bf3ff640f3ac9fa328f695535458d152549c9dc5db489ad2f claim_bytes=4162 claim_sha256=7e53218f0efec1385ae9044d00ba3e3f39a27cc73b62df4955520cfa8c8fdec4
	Elapsed (wall clock) time (h:mm:ss or m:ss): 1:12.99
	Maximum resident set size (kbytes): 38792408
```

SP1's compressed proof of the whole request's verifier on the card (`sp1-full-N.txt`), and SP1's verifier on the
machine's CPU (`sp1-verify.txt`):

```
(sp1-full-1.txt)
RESULT card_sp1_client backend=cuda client_s=0.736
RESULT card_sp1_prove backend=cuda kind=compressed setup_s=14.333 prove_s=28.420 proof_bytes=1276835 proof_sha256=3ea59299c1f3c0e660f5831f7405dee31d1caada42388b50eb0baae3986b07a2 public_values_bytes=4266 public_values_equal_claim_C_sizes=yes
	Elapsed (wall clock) time (h:mm:ss or m:ss): 0:43.87
	Maximum resident set size (kbytes): 188784
RESULT card_sp1_verify kind=compressed sp1_version=v6.1.0 vkey=0x000e8c89f9b29ef46ddac2e85668dff44158bdef5d6c76e3931bf43aa107d8a6 proof_bytes=1276835 proof_sha256=3ea59299c1f3c0e660f5831f7405dee31d1caada42388b50eb0baae3986b07a2 verify_s=0.043 verdict=VERIFIED public_values_equal_claim_C_sizes=yes
```

## The laptop

The laptop's commands on the card's files, at the commit of the bundle:

```
$ crates/tensor-host/target/release/tensor model-root out/gpt2-int.bin
RESULT model_root R=96361072cd714a5d92d06515d21a634db86b13127fc73b3372464f015e687777 sha256=9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a file_bytes=128057104 elements=134217728 log_n=27 columns=8 values_s=0.224 commit_s=15.245 peak_rss_MB=5174.3 sizes=12,768,12,6,3072,50257,1024,22528,14
$ crates/tensor-host/target/release/tensor card-sp1-verify out/gpt2-int.bin out/m26/run-l40s/files/results/full.claim out/m26/run-l40s/files/results/full.proof out/m26/run-l40s/files/results/full.sp1
RESULT card_sp1_verify kind=compressed sp1_version=v6.1.0 vkey=0x000e8c89f9b29ef46ddac2e85668dff44158bdef5d6c76e3931bf43aa107d8a6 proof_bytes=1276835 proof_sha256=3ea59299c1f3c0e660f5831f7405dee31d1caada42388b50eb0baae3986b07a2 verify_s=0.028 verdict=VERIFIED public_values_equal_claim_C_sizes=yes
$ crates/tensor-host/target/release/tensor model-guest out/gpt2-int.bin out/m26/run-l40s/files/results/full.claim out/m26/run-l40s/files/results/full.proof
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

## Time run: single

`time-single.txt`, `tensor card-prove` with the options `single` under `/usr/bin/time -v`:

```
RESULT card_witness T=1024 piece=28 part="the forward pass of crates/model" seconds=1.594
RESULT card_witness T=1024 piece=28 part="the cells and the products' outputs" seconds=20.243
RESULT card_witness T=1024 piece=28 part="the uses of the tables' rows" seconds=2.734
RESULT card_witness T=1024 piece=28 part="the table of exceptions" seconds=0.005
RESULT card_witness_part T=1024 piece=28 part="the embedding" seconds=0.180
RESULT card_witness_part T=1024 piece=28 part="block 0" seconds=3.697
RESULT card_witness_part T=1024 piece=28 part="block 1" seconds=5.735
RESULT card_witness_part T=1024 piece=28 part="block 2" seconds=5.797
RESULT card_witness_part T=1024 piece=28 part="block 3" seconds=5.554
RESULT card_witness_part T=1024 piece=28 part="block 4" seconds=5.475
RESULT card_witness_part T=1024 piece=28 part="block 5" seconds=5.796
RESULT card_witness_part T=1024 piece=28 part="block 6" seconds=4.280
RESULT card_witness_part T=1024 piece=28 part="block 7" seconds=5.552
RESULT card_witness_part T=1024 piece=28 part="block 8" seconds=5.161
RESULT card_witness_part T=1024 piece=28 part="block 9" seconds=5.271
RESULT card_witness_part T=1024 piece=28 part="block 10" seconds=4.548
RESULT card_witness_part T=1024 piece=28 part="block 11" seconds=5.550
RESULT card_witness_part T=1024 piece=28 part="the head" seconds=6.290
RESULT card_trees T=1024 piece=28 states_a_call=0
RESULT card_phase T=1024 piece=28 phase="commitment of the request" seconds=9.881
RESULT card_phase T=1024 piece=28 phase="the trees' leaves" seconds=0.733
RESULT card_phase T=1024 piece=28 phase="lookup arguments" seconds=5.704
RESULT card_phase T=1024 piece=28 phase="zero-checks" seconds=4.408
RESULT card_phase T=1024 piece=28 phase="products" seconds=3.995
RESULT card_phase T=1024 piece=28 phase="batching" seconds=3.435
RESULT card_phase T=1024 piece=28 phase="opening of the request" seconds=6.043
RESULT card_phase T=1024 piece=28 phase="opening of R" seconds=4.566
RESULT card_part T=1024 piece=28 part="lookup arguments: the sides' values" seconds=0.002
RESULT card_part T=1024 piece=28 part="zero-checks: the inputs laid out by the host" seconds=0.193
RESULT card_part T=1024 piece=28 part="zero-checks: the engine's pass" seconds=3.796
RESULT card_part T=1024 piece=28 part="zero-checks: the boxes' values" seconds=0.406
RESULT card_part T=1024 piece=28 part="zero-checks: the prover's own checks" seconds=0.001
RESULT card_host T=1024 piece=28 part="witness: cells to the card" seconds=1.602
RESULT card_host T=1024 piece=28 part="witness: inputs to the card" seconds=0.241
RESULT card_host T=1024 piece=28 part="witness: inputs laid out" seconds=0.163
RESULT card_host T=1024 piece=28 part="witness: counts merged" seconds=0.045
RESULT card_host T=1024 piece=28 part="trees" seconds=15.431
RESULT card_host T=1024 piece=28 part="inputs laid out" seconds=0.044
RESULT card_host T=1024 piece=28 part="inputs to the card" seconds=0.015
RESULT card_host T=1024 piece=28 part="the sides" seconds=0.001
RESULT card_host T=1024 piece=28 part="zero-checks: inputs laid out" seconds=0.193
RESULT card_host T=1024 piece=28 part="zero-checks: inputs to the card" seconds=0.168
RESULT card_host T=1024 piece=28 part="columns to the card" seconds=0.614
RESULT card_prove T=1024 P=512 R=512 piece=28 table=card lay=card profile=no recounted=0 card="NVIDIA L40S" card_memory_MB=47676 card_peak_MB=33417 threads=15 arguments=27 cut_sumchecks=1 R_values_s=1.282 witness_s=24.597 commit_R_s=16.076 proof_s=38.838 request_s=63.435 verify_native_s=0.225 proof_bytes=6295904 proof_sha256=ee299cfa756d05676930ed50d2b7f7633b2202dfbf79a218b7b2dcdf2fa06859 peak_rss_MB=39723.2
RESULT card_claim T=1024 piece=28 accepted=yes reply_equal_request=yes reply_tokens=512 outputs_equal_crates_model=yes R=96361072cd714a5d92d06515d21a634db86b13127fc73b3372464f015e687777 C=733e0561f29a842bf3ff640f3ac9fa328f695535458d152549c9dc5db489ad2f claim_bytes=4162 claim_sha256=7e53218f0efec1385ae9044d00ba3e3f39a27cc73b62df4955520cfa8c8fdec4
	Elapsed (wall clock) time (h:mm:ss or m:ss): 1:25.03
	Maximum resident set size (kbytes): 38792204
```

## The runs' proofs

`times.txt`, each run's proof compared with the exit test's by `cmp`:

```
TIMES run=single same_bytes_as_full=yes
```

## The figures

`python3 -I model/m26_card.py research/runs/M26-card.md`, on this record:

```
== M26's exit test, roadmap item 20 (research/runs/M26-card.md, one L40S, 15 CPUs): the witness 24.531 s and the proof 28.483 s, 53.014 s; SP1's compressed proof 28.420 s; in all 81.434 s (measured), over 0.026460 GPU-seconds of serving (measured, M12's third machine, another machine with an L40S): 3,078 times serving (derived), within the goal of 10,000; the proof is M20's byte for byte (its SHA-256)
   the build is for the machine's own CPU (`-C target-cpu=native`), and a call of the trees' permutation took 16 states (measured: the record's lines BUILD and `RESULT card_trees`)
   M23's exit test, on another machine with an L40S: 77.656 s and 29.369 s, 107.025 s, 4,045 times over the same serving time; the control between the two machines: SP1's smallest compressed proof took 1.594 s here and 1.645 s there, 0.969 times (measured; derived)
== the Merkle trees on the one machine, the same proof byte for byte (measured; the ratios derived): a state at a time (the run single) 15.431 s of a request of 63.435 s; 16 states a call (the exit test) 5.120 s of 53.014 s: 0.332 of the trees' time, and 10.421 s less for the request, of which the trees are 10.311 s
== part by part, M23's exit test (another machine: the control above) and this one (measured; the last column derived):
   | Part | M23 | M26 | M26 over M23 |
   |---|---|---|---|
   | witness: the forward pass of crates/model | 4.846 s | 1.585 s | 0.327 |
   | witness: the cells and the products' outputs | 23.263 s | 20.174 s | 0.867 |
   | witness: the uses of the tables' rows | 2.706 s | 2.748 s | 1.016 |
   | witness: the table of exceptions | 0.005 s | 0.005 s | 1.000 |
   | proof: commitment of the request | 13.597 s | 4.807 s | 0.354 |
   | proof: the trees' leaves | 0.733 s | 0.733 s | 1.000 |
   | proof: lookup arguments | 5.709 s | 5.702 s | 0.999 |
   | proof: zero-checks | 4.344 s | 4.402 s | 1.013 |
   | proof: products | 4.615 s | 3.982 s | 0.863 |
   | proof: batching | 3.422 s | 3.415 s | 0.998 |
   | proof: opening of the request | 7.900 s | 3.419 s | 0.433 |
   | proof: opening of R | 6.436 s | 1.951 s | 0.303 |
   | the witness | 30.836 s | 24.531 s | 0.796 |
   | the proof | 46.820 s | 28.483 s | 0.608 |
   | the witness and the proof | 77.656 s | 53.014 s | 0.683 |
   | SP1's compressed proof | 29.369 s | 28.420 s | 0.968 |
   | in all | 107.025 s | 81.434 s | 0.761 |
== the parts of the witness's cells, each timed from its start to its end beside the others (measured): the longest the head 6.257 s, the shortest the embedding 0.181 s; their sum 69.151 s (derived) on 15 CPUs. The whole took 20.174 s: 13.917 s more than its longest part (derived), the time before the parts start and after the last ends
== the largest parts that are the CPUs' alone in the exit test (measured; the sum derived): the Merkle trees 5.120 s; witness: the forward pass of crates/model 1.585 s; witness: the cells and the products' outputs 20.174 s; proof: products 3.982 s; in all 30.861 s of the request's 53.014 s
== SP1's step is 34.9 % of the exit test's 81.434 s, the witness 30.1 % and the proof 35.0 % (derived)
== B's stop rule (D-025), GPT-2 124M over 20,000 times serving on every card timed: not met on this L40S (3,078 times, over the serving time of M12's third machine, another machine)
== GPU-hours of item 20 (derived from the records' MACHINE lines: each machine from its creation to its release, as the laptop's clock read them; not a billed figure): NVIDIA L40S 0.329 (card1, research/runs/M26-card.md); NVIDIA H200 0.664 (card1, research/runs/M26-h200.md); NVIDIA L40S 0.307 (card1, research/runs/M27-card.md); NVIDIA H200 0.648 (card1, research/runs/M27-h200.md): 1.948 of the ceiling of 3, within it
```
