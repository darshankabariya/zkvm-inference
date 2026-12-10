# Record of milestone M21: GPT-2 124M's full request with build B on one H200

**State, 8 Dec 2026: done, on one rented H200.** Milestone M21 is roadmap item 15
([`../../plan/ROADMAP.md`](../../plan/ROADMAP.md); the plan is section 12 of
[`../../docs/07-stage4-build-b.md`](../../docs/07-stage4-build-b.md)). It proves GPT-2 124M's full request
`tests/requests/gpt2-512x512.txt`, 512 + 512 tokens, with build B on one rented H200: the passes of
`crates/tensor-card` on the card, the witness and the rest of the prover on 15 of the machine's CPUs, then SP1's
compressed proof of the whole request's verifier (`crates/tensor-model-guest`, M19's guest program) made on the same
card, and that proof verified on the laptop by SP1 6.10.0's verifier. Its exit test is the exit test of items 14 and
15 on a card: items 1, 2, 3, 5 and 7 here. Item 4, the tamper cases, is M19's: they are cases of the verifier and of
the guest program this card's proof is checked by, and both are M19's, unchanged (the program's SHA-256 below is the
one of M19's record); none was tried on this card's proof. Item 6, the laptop's memory, is M19's too.

GPU-hours: 0.786 for this record's three machines, 1.758 with the four of M20's record (derived, the MACHINE lines),
of the maintainer's cap of 10 for items 14 and 15. Only GPT-2 124M, as the maintainer decided on 8 Dec 2026. No rental
provider is named here and no price is given (D-014).

No security claim is made for anything in this record. VERIFIED means that SP1's verifier accepts the proof for the
program it names and that the public values are the claim, C and the model's sizes. Nothing here says that the tensor
proof, a digest or a check is sound or secure, and no parameter is claimed to give any level of security. The card's
times are set beside serving on a card of the same model only, and beside no other system.

Every number below is graded:
- **measured**, with its command in the sections after the summary;
- **derived** by `model/m20_card.py` from the RESULT lines of this record;
- **asserted**: the serving time of a reply on an H200, the inference-proofs benchmark's (release v1.0, 4 Dec 2026),
  not reproduced: no serving run of this project was made on an H200, so the H200's multiple has no control;
- **projected**: the plan's figures (`model/item14_plan.py`), set beside the measured ones.

## What was found

**The exit test passed on the H200** (items 1, 2, 3, 5 and 7; the card's section and the laptop's below). The
card's check passed before any time was taken: `crates/tensor-card`'s tests, built for the card, gave the CPU
prover's proof word for word on the synthetic models and on GPT-2's request of 16 + 16 tokens (`CHECK exit=0`). Then:

1. **The reply.** The claim's reply is the request file's 512 tokens (`reply_equal_request=yes`), and the witness's
   residual stream and logits are what `crates/model` gives at every one of the 1,024 positions
   (`outputs_equal_crates_model=yes`).
2. **The claim.** The guest's public values are the claim of `SPEC-0001`, section 10 (4,162 bytes), then `C` and the
   nine sizes, 4,266 bytes in all, which `model/m20_card.py` encodes again from the request file and `R` and finds
   equal byte for byte; `R` is the root `tensor model-root` computes from the weights file on the laptop, the `R` of
   M19's record.
3. **Verified.** The tensor proof was accepted natively on the card's machine, and by the guest in SP1's executor on
   the laptop at each of its eight stops with exit code 0. SP1's compressed proof of the guest's run, made on the
   card, was accepted by SP1 6.10.0's verifier on the machine's CPU and, fetched, on the laptop: the same file by its
   SHA-256, with the same verifying key.
5. **The control.** SP1's smallest compressed proof took 1.653 s on this machine (measured), 0.619 times M16's H200
   (derived). The serving time of a reply on an H200 is the benchmark's, asserted, not of a run of this project: no
   serving run is set beside this card.
7. **The figures**, from `model/m20_card.py` (the last section).

Items 4 and 6 are M19's: the tamper cases are of the verifier and the guest program that checked this proof, both
M19's and unchanged, and none was tried on this card's proof; the laptop's memory is the laptop's.

**The full request on the H200** (measured, one run, the prover bound to 15 CPUs; derived by `model/m20_card.py`):

| | The full request, 512 + 512 tokens, a piece of 2^28 | Grade |
|---|---|---|
| Lookup arguments, each one tree (Q35's form); sumchecks of cut domains | 27; 1 | derived |
| The witness, on the CPUs | 149.642 s | measured |
| The proof: the card's passes, and the host's work inside them | 294.785 s | measured |
| The request: the witness and the proof | 444.427 s | measured |
| Of it on the CPUs: the witness and the host's work inside the card's passes | 302.792 s, 68.1 % | measured; derived |
| SP1's compressed proof of the guest's run, on the card; its key's set-up, once a program | 41.334 s, 8.5 % of the total; 12.078 s | measured; derived |
| The request with SP1's part | 485.761 s | derived |
| The serving time of a reply on an H200 | 0.010218 GPU-seconds | asserted |
| The request over it | 47,538 times serving | derived |
| `R` of the whole file, committed once a model, apart | 23.885 s | measured |
| The proof; SP1's compressed proof | 6,295,904 bytes; 1,276,835 bytes | measured |
| The card's peak memory; the process's | 32,883 MB of 150,121 MB; 41,142.8 MB | measured |
| The guest's prover gas: as SP1 reports it; with the input rows it leaves out | 238,388,162 PGU; 247,129,191 PGU | measured; derived |

- **The multiple is of one request proved alone, on 512 + 512 tokens**, over the benchmark's serving time on an H200,
  which is asserted and has no control here. It is over the goal of 10,000 times, and over B's line of 20,000 times
  on this card. B's stop rule reads the line on every card timed, and the L40S of M20 is under it, at 16,575 times
  its serving time (derived, `model/m20_card.py`): the rule is not met.
- **The same tensor proof on both cards.** The proof is the file the L40S of M20 made, byte for byte (its SHA-256,
  `ee299cfa...`), as the card's check, which holds each card's passes to the CPU prover's proof word for word on
  smaller requests, leads one to expect: the two cards gave the same words. SP1's compressed proofs of the guest's
  run differ between the two machines, and both verify.
- **The CPUs' part.** Of the request's witness and proof, 68.1 % was work on the machine's CPUs: the witness, whose
  largest part is the uses of the tables' rows (119.476 s), and the host's work inside the card's passes, whose
  largest part is laying out, on the CPUs, the inputs each lookup argument's leaves read (`CardEngine::leaves`,
  "inputs laid out", 97.745 s of the trees' leaves' 103.628 s). The rest, 141.635 s, is the card's work and what
  waits for it, with the CPUs' work that the passes do not time apart, the products' sumchecks among it (the
  phase "products", 5.292 s in all); the card's own time was not taken apart from it.
- **Beside the projections** (projected; `model/m20_card.py` sets them beside the run). Item 14's plan at 2^28 has 14
  lookup arguments, the verifier's gas 105,341,437 PGU and the proof 6,038,064 bytes: here 27 arguments, since a
  lookup's leaves cover its domain's padded side (M19), the gas 2.35 times the plan's and the proof 1.04 times. M16's
  projection for an H200, in the same form, has the tensor proof at 13.33 s, SP1's own part at 14.79 s and 2,752 times
  serving: here 33.3, 2.79 and 17.3 times those, on a machine whose control took 0.619 times M16's H200's. M16's
  projection timed the passes alone, on synthetic input, and put the witness and the work its bench did not time on
  the card at the serving run's share of its peak rates; here the witness and part of each pass ran on the CPUs.
- **The gas is of one tree a lookup argument, at a piece of 2^28.** As the maintainer decided on 8 Dec 2026, D-024's
  line does not stop items 14 and 15: the gas is recorded with its form and its piece.
- **No security claim**, as above. The CPU's and the card's times predict nothing for other cards.

## What was not measured, and what is left open

- **One run.** The full request was proved once on one H200, and SP1's proof made once; the first H200 that ran is in
  "How it was run". Nothing was repeated, so no spread of the times is known.
- **No serving run on an H200.** The serving time is the benchmark's, asserted and not reproduced; the multiple has no
  control of serving.
- **The card's time was not taken apart** from what waits for it: each phase was timed as a whole, with the host's
  work inside it; the kernels were not timed one by one.
- **The witness stays on the CPUs.** No part of it ran on the card, nor the laying out of the lookups' inputs; how
  much of the 68.1 % a card would take was not measured.
- **The tamper cases** are M19's, on M18's request at a piece of 2^22, and say nothing about changes that were not
  tried; none was tried on this card's proof.
- **Gemma 3 270M** was not proved on a card: the maintainer decided on 8 Dec 2026 that it follows later.
- **No security claim**, as above.

## How to read it

- The lines under `## Card 1: NVIDIA H200` are those the card's run saved (`scripts/m20-gpu.sh`, its results'
  files), copied without change but for the machine's paths; those under `## The laptop` are the laptop's commands on
  the card's files. `model/m20_card.py` reads both and refuses a record whose figures do not hold together
  (`tests/stage4/test_m20_card.py` changes copies of made-up records and checks that each change is refused).
- The MACHINE lines are the laptop's clock at the machine's creation and at its release.

## How it was run

- **The code.** Commit `d806630` of the branch of milestone M20, before its pull request was opened: M20's code
  (`dd137d5`, the passes of the whole request's prover on a card, the card's commands and the kit) and the fix of the
  kit that the second machine's build called for (below). `scripts/m20-bundle.sh` on the laptop ran
  `scripts/m20-local.sh`, which passed, then built `crates/tensor-host` and `crates/tensor-card`'s tests from the
  bundle's archive alone, offline, as the machine would, and wrote `out/m20/m20-bundle.tar`: 151,971,840 bytes,
  SHA-256 `81aa090073e5112b66d2e60d8585f09c02a3430a759582803d00b001de0ad1bf`. Its line of the whole request's verifier
  is the one of M19's record: the guest program is M19's, unchanged.
- **The machines.** Each a rented virtual machine with one H200, 16 CPUs of which the run took 15, 196 GiB of memory
  and 200 GiB of disk, with Ubuntu 24.04, NVIDIA's driver 570 and CUDA 12.8. Before the bundle was copied to it,
  commands outside this repository checked the card and its compute capability, nvcc, the CPUs, the memory, the disk,
  and that the hosts M5's set-up downloads from answered. The bundle was copied in eight parts at once, joined on the
  machine, and its SHA-256 compared there; the run started with:

  ```
  cd ~ && tar xf m20-bundle.tar && cd m20-bundle
  export PATH=/usr/local/cuda/bin:$PATH
  bash m20-gpu.sh
  ```

  `scripts/m20-gpu.sh` ran each step its header describes: the card, nvcc on `cuda/card.cu` before anything else, the
  CPUs, SP1's set-up and the control through M5's scripts, the build, the card's check, the full request under
  `taskset` on the 15 CPUs and `/usr/bin/time -v`, then SP1's compressed proof of the guest's run on the card and
  SP1's verifier on the machine's CPU. The laptop copied `m20-results.tar` after each step and, once the log's last
  line was `M20 GPU DONE`, the results and `m20-gpu.log`, then released the machine.
- **What did not go as planned.** No L40S could be had first (M20's record); the H200 was rented instead, item 15
  before item 14's card. The first H200 was released before anything ran: one stream to it carried 0.25 MB a second,
  too slow for the bundle; the bundle has been sent in parts at once since. On the second, the card's code went
  through nvcc for `sm_90` in 38 s, SP1's set-up found both recorded programs identical, and the control took 1.652 s;
  then the build stopped: `crates/tensor/prove/Cargo.toml` declares the example `counts`, and the bundle lacked its
  file, which cargo looks for even when it builds no example. The machine was released, the kit fixed on the laptop
  (`d806630`), and a third H200 rented. The third ran to `M20 GPU DONE` at 11:45:22 UTC; the laptop's helper, which
  fetches the results and releases the machine, had been changed while it ran and stopped on the change before
  releasing it. The results and the log were fetched by hand, their SHA-256 compared with the machine's, and the
  machine released at 11:57:01, about 12 minutes after its run ended. All three machines count in the GPU-hours,
  the third until its release.
- Nothing of the rental but its GPU-hours is in this record (D-014).

## The machines

One line a rented machine: the laptop's clock (UTC) when the command that created it was sent, and once the command
that released it had returned; `run` names the card's section of its run, or `none`. `model/m20_card.py`
derives the GPU-hours from these lines and those of M20's record: 0.786 here and 1.758 in all, of the cap of 10 that
the maintainer set for items 14 and 15 (derived; not a billed figure).

```
MACHINE card="NVIDIA H200" created=2026-12-08T10:53:19Z released=2026-12-08T10:55:51Z run=none
MACHINE card="NVIDIA H200" created=2026-12-08T10:57:17Z released=2026-12-08T11:06:09Z run=none
MACHINE card="NVIDIA H200" created=2026-12-08T11:21:16Z released=2026-12-08T11:57:01Z run=card1
```

## Card 1: NVIDIA H200

The steps of the run as its log `m20-gpu.log` dates them (UTC):

```
== 2026-12-08T11:25:08Z the bundle
commit: d806630ac7a0b2cb6fc08aea40180e2a976f2a27
== 2026-12-08T11:25:08Z the card
== 2026-12-08T11:25:44Z the CPUs and the memory
== 2026-12-08T11:25:44Z SP1's set-up and the control: SP1's smallest compressed proof, through the scripts of milestone M5
== 2026-12-08T11:30:03Z the build: the guest programs of the bundle, crates/tensor-host with the card's passes for sm_90
== 2026-12-08T11:32:44Z the card's check: its passes against the CPU prover, word for word
== 2026-12-08T11:36:33Z the full request at a piece of 2^28, the card's passes, 15 CPUs
== 2026-12-08T11:44:24Z SP1's compressed proof of the whole request's verifier, on the card
== 2026-12-08T11:45:19Z SP1's verifier on this machine's CPU
M20 GPU DONE (2026-12-08T11:45:22Z)
```

The machine's `card.txt`, `cpus.txt`, `nvcc.txt`, `build.txt` and `model-program.txt`:

```
name, compute_cap, memory.total [MiB], driver_version, clocks.max.sm [MHz], clocks.max.memory [MHz], power.limit [W], pcie.link.gen.max, pcie.link.width.max
NVIDIA H200, 9.0, 143771 MiB, 570.211.01, 1980 MHz, 3201 MHz, 700.00 W, 5, 16
CPUS n=15 list=0,1,2,3,4,5,6,7,8,9,10,11,12,13,14 allowed=16 model="Intel(R) Xeon(R) Platinum 8468" memory_kib=206122968
DISK free_kib=180005880
Cuda compilation tools, release 12.8, V12.8.93
Build cuda_12.8.r12.8/compiler.35583870_0
NVCC card.cu sm_90 built in 36 s
cargo 1.99.0 (5f94df478 2026-08-27)
rustc 1.99.0 (b940084d7 2026-09-28)
BUILD sm_90 build_s=157 tensor_sha256=bde02ed4f0ff0a3b753ae9e8a265f97b6c4da69ecbea96c18ec5bb1858fcc088
RESULT model_program bytes=845752 sha256=bbd53dc0161742d79950bbc2967a86aafa81b8b413ac3289e47a089a4fa68e19 vkey=0x006026f00cafeb4d7e7cb89f2abed521b071bbafb50aaf95f43d7b5d8b9183f5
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
RESULT prove prover=cuda kind=compressed mode=checked prompt=4 reply=5 weights_bytes=5944 hints_bytes=8144 cycles=not-counted gas=not-counted client_s=1.092 setup_s=12.184 prove_s=1.653 sp1_verify_s=0.046 peak_rss_bytes=41230336 gpu_server_peak_rss_bytes=12516421632 proof_bytes=1272703 public_values_bytes=134 vkey=0x00367bc866312a25d0d138a577695815130880f4ba811b03f1c12ae7b6dada82 requests=1
VERIFIED
CONTAINER proof=smallest samples=2 mean_cpus=1.09 periods=0 throttled_periods=0 throttled_s=0.000
GPU RUN DONE: 1 proof(s) made and verified, 15 s
```

The card's check (`check.txt`), its passes against the CPU prover:

```
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test the_tables_passes_give_the_cpus_proof_on_the_synthetic_models ... ok
test the_tables_passes_give_the_cpus_proof_on_gpt2_at_16_and_16 has been running for over 60 seconds
test the_tables_passes_give_the_cpus_proof_on_gpt2_at_16_and_16 ... ok
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 125.40s
test every_kind_of_gpt2_and_of_the_synthetic_models_gives_the_rusts_terms ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
CHECK exit=0 wall_s=229
```

The full request (`full.txt`, `tensor card-prove` under `/usr/bin/time -v`):

```
RESULT card_witness T=1024 piece=28 part="the forward pass of crates/model" seconds=5.831
RESULT card_witness T=1024 piece=28 part="the cells and the products' outputs" seconds=24.314
RESULT card_witness T=1024 piece=28 part="the uses of the tables' rows" seconds=119.476
RESULT card_witness T=1024 piece=28 part="the table of exceptions" seconds=0.008
RESULT card_phase T=1024 piece=28 phase="commitment of the request" seconds=32.203
RESULT card_phase T=1024 piece=28 phase="the trees' leaves" seconds=103.628
RESULT card_phase T=1024 piece=28 phase="lookup arguments" seconds=2.868
RESULT card_phase T=1024 piece=28 phase="zero-checks" seconds=131.912
RESULT card_phase T=1024 piece=28 phase="products" seconds=5.292
RESULT card_phase T=1024 piece=28 phase="batching" seconds=3.012
RESULT card_phase T=1024 piece=28 phase="opening of the request" seconds=8.156
RESULT card_phase T=1024 piece=28 phase="opening of R" seconds=7.679
RESULT card_host T=1024 piece=28 part="columns made" seconds=14.068
RESULT card_host T=1024 piece=28 part="columns to the card" seconds=3.475
RESULT card_host T=1024 piece=28 part="trees" seconds=27.733
RESULT card_host T=1024 piece=28 part="inputs laid out" seconds=97.745
RESULT card_host T=1024 piece=28 part="inputs to the card" seconds=10.128
RESULT card_host T=1024 piece=28 part="the sides" seconds=0.001
RESULT card_prove T=1024 P=512 R=512 piece=28 table=card card="NVIDIA H200" card_memory_MB=150121 card_peak_MB=32883 threads=15 arguments=27 cut_sumchecks=1 R_values_s=1.434 witness_s=149.642 commit_R_s=23.885 proof_s=294.785 request_s=444.427 verify_native_s=0.251 proof_bytes=6295904 proof_sha256=ee299cfa756d05676930ed50d2b7f7633b2202dfbf79a218b7b2dcdf2fa06859 peak_rss_MB=41142.8
RESULT card_claim T=1024 piece=28 accepted=yes reply_equal_request=yes reply_tokens=512 outputs_equal_crates_model=yes R=96361072cd714a5d92d06515d21a634db86b13127fc73b3372464f015e687777 C=733e0561f29a842bf3ff640f3ac9fa328f695535458d152549c9dc5db489ad2f claim_bytes=4162 claim_sha256=7e53218f0efec1385ae9044d00ba3e3f39a27cc73b62df4955520cfa8c8fdec4
	Elapsed (wall clock) time (h:mm:ss or m:ss): 7:51.62
	Maximum resident set size (kbytes): 40178492
```

SP1's compressed proof of the whole request's verifier on the card (`sp1-full-N.txt`), and SP1's verifier on the
machine's CPU (`sp1-verify.txt`):

```
(sp1-full-1.txt)
RESULT card_sp1_client backend=cuda client_s=0.911
RESULT card_sp1_prove backend=cuda kind=compressed setup_s=12.078 prove_s=41.334 proof_bytes=1276835 proof_sha256=2b1f47bb08e69b3326eb730753c0d5ccd70b07b51e04cb96a935ad7e418353db public_values_bytes=4266 public_values_equal_claim_C_sizes=yes
	Elapsed (wall clock) time (h:mm:ss or m:ss): 0:54.57
	Maximum resident set size (kbytes): 188396
RESULT card_sp1_verify kind=compressed sp1_version=v6.1.0 vkey=0x006026f00cafeb4d7e7cb89f2abed521b071bbafb50aaf95f43d7b5d8b9183f5 proof_bytes=1276835 proof_sha256=2b1f47bb08e69b3326eb730753c0d5ccd70b07b51e04cb96a935ad7e418353db verify_s=0.045 verdict=VERIFIED public_values_equal_claim_C_sizes=yes
```

## The laptop

The laptop's commands on the card's files, at the commit of the bundle:

```
$ crates/tensor-host/target/release/tensor model-root out/gpt2-int.bin
RESULT model_root R=96361072cd714a5d92d06515d21a634db86b13127fc73b3372464f015e687777 sha256=9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a file_bytes=128057104 elements=134217728 log_n=27 columns=8 values_s=0.229 commit_s=15.208 peak_rss_MB=5092.1 sizes=12,768,12,6,3072,50257,1024,22528,14
exit 0
$ crates/tensor-host/target/release/tensor card-sp1-verify out/gpt2-int.bin out/m20/run-h200/files/results/full.claim out/m20/run-h200/files/results/full.proof out/m20/run-h200/files/results/full.sp1
RESULT card_sp1_verify kind=compressed sp1_version=v6.1.0 vkey=0x006026f00cafeb4d7e7cb89f2abed521b071bbafb50aaf95f43d7b5d8b9183f5 proof_bytes=1276835 proof_sha256=2b1f47bb08e69b3326eb730753c0d5ccd70b07b51e04cb96a935ad7e418353db verify_s=0.028 verdict=VERIFIED public_values_equal_claim_C_sizes=yes
exit 0
$ crates/tensor-host/target/release/tensor model-guest out/gpt2-int.bin out/m20/run-h200/files/results/full.claim out/m20/run-h200/files/results/full.proof
RESULT model_guest T=1024 stop=0 stage="read" exit=0 cycles=1394 gas=4257 gas_of_stage=4257 poseidon2=0 sha_compress=1 public_values_bytes=0 wall_s=0.0
RESULT model_guest T=1024 stop=1 stage="claim" exit=0 cycles=66690790 gas=61248626 gas_of_stage=61244369 poseidon2=261 sha_compress=8 public_values_bytes=0 wall_s=1.0
RESULT model_guest T=1024 stop=2 stage="lookup arguments" exit=0 cycles=87736800 gas=80844303 gas_of_stage=19595677 poseidon2=37723 sha_compress=8 public_values_bytes=0 wall_s=1.3
RESULT model_guest T=1024 stop=3 stage="zero-checks" exit=0 cycles=148903322 gas=137634188 gas_of_stage=56789885 poseidon2=64047 sha_compress=8 public_values_bytes=0 wall_s=2.2
RESULT model_guest T=1024 stop=4 stage="products" exit=0 cycles=162387765 gas=149740258 gas_of_stage=12106070 poseidon2=68001 sha_compress=8 public_values_bytes=0 wall_s=2.4
RESULT model_guest T=1024 stop=5 stage="batching" exit=0 cycles=215950331 gas=201215801 gas_of_stage=51475543 poseidon2=68179 sha_compress=8 public_values_bytes=0 wall_s=3.2
RESULT model_guest T=1024 stop=6 stage="opening of the request" exit=0 cycles=232297837 gas=225085873 gas_of_stage=23870072 poseidon2=139553 sha_compress=10970 public_values_bytes=0 wall_s=3.6
RESULT model_guest T=1024 stop=7 stage="opening of R" exit=0 cycles=243663461 gas=238388162 gas_of_stage=13302289 poseidon2=210927 sha_compress=11848 public_values_bytes=4266 wall_s=3.9
RESULT model_guest public_values_bytes=4266 begin_with_claim=yes equal_claim_C_sizes=yes public_values=030000000200000096361072cd714a5d92d06515d21a634db86b13127fc73b3372464f015e6877770a000000696e74677074322d76310100000000020000d00100005267000054050000060100006e1b00007b010000a94400000b00000022010000bc9c00003c1800007b01000006010000831a00005f01000001010000140d00006c1900001e010000b7220000f8030000541200001f0100005f020000fd0300000d0000005f05000026020000881f000067140000a1020000310200009701000024030000e00200007b01000006010000289b00000b000000db0100006a02000006010000622e00005d0d0000ff010000890d0000a1020000540b000040040000251b000022010000d20900001303000006010000f54200000b0000002a770000de02000069600000220100005b0400005d860000900200007a050000571400000d0000001430000001010000ec5f0000910300001e010000f00b00001f0100000101000034060000fb0600000b000000ef02000006010000853500000b000000220100009f1000005e0200003d3b000049010000960d00007f0900000d000000ac0c0000fd3100001f01000001010000b2190000040100001e0100007c0600000b000000ef02000001010000326300001e0100004c2000000b00000022010000d0010000a80c0000591a00008c1b00003f010000670d0000241800001c010000b107000006010000bc050000101e00001c0100008e1300004901000006010000360500001e01000006010000660200000d000000226a0000fc010000f78500000601000025120000aa030000cb0400001302000046010000de0200001e010000970200003b1b000026020000785300000d000000a27300003f01000006010000cb1d0000c70600001e01000006010000aa1e0000e10100000f030000a70100001c01000020000000824200009a090000351e0000a00100001b0f000097020000bd180000a60100001202000057020000df7600001c010000aa0400000d0000007106000006010000bd180000de2900003f010000010100007a05000057020000df7600007b01000006010000e0020000911e00000b00000063040000ba0400001e0100000601000043a600002e07000006010000911e0000d3010000130b0000050200007d0600000b0000000b020000060100008242000075450000cc080000db01000006010000d4450000fc040000de11000001000000712d000059010000b10d00001c010000a116000006010000134f0000a5060000ad07000084a700000d0000006e010000280000007c0300000b0200002902000013020000d1010000dd1900000b000000000e0000a1020000ee0200009701000050080000760600000d0000006e0100002800000026020000060100003b2000001f01000068020000fd0300006a02000006010000000c0000ad6d00000b00000022010000c2020000460100003a010000cc010000b3020000b10d000001000000cb100000fb0a000007000000186a0000270a0000c6000000dc000000dc000000dc0000006b9100002f350000060100004c0600001e01000001010000470500001e0100004a0c00000b00000089010000e81900006302000006010000470500003e010000a51900000e0200003b3e0000c6000000dc000000dc000000dc0000006302000097010000e70e000019000000c6000000dc000000dc000000dc000000dc000000dc000000dc000000dc000000a105000091020000c6000000dc000000dc000000dc000000a80900001c03000091020000c6000000dc000000dc000000dc00000049010000c40700001f010000e70e000019000000c6000000dc000000dc000000dc000000dc000000dc000000dc000000dc000000a8090000ed3d0000c4070000c6000000dc000000dc000000dc000000a1050000e85600001c010000310900004901000006010000e2570000b01400001900000001010000612b00000b000000a0050000152b0000942d00000b000000010100007a050000270e0000f36b00000b000000de020000718d00000b0000002a1d00001f0100000101000006170000474d00000b00000001010000826d00005f01000080360000173500000b00000001010000cd020000f51700004c1800000b000000b6160000275f00000b00000092180000398900000b00000001010000870f00001e01000006010000484b00000b000000220100002a4f0000c11c00008901000013120000410100000b0000003a010000cc0200000d0e00001c010000f1040000eb0600000601000000170000ca0200009d2300009702000094120000ca0800003f010000e7a200000d0000002a120000950200001f010000a2020000431200009e020000750400000601000005050000220100000a090000730c00006e030000900700001f01000006010000241800000d000000ea03000006010000e30d000047080000ba250000000500001e0600003e0e0000a304000013030000ff01000082030000090800001f0100000101000095050000a4050000551400007bad00000d0000007f01000023160000f30300001f010000bc19000094440000a60100000601000061060000220100007c060000a6010000060100002c2400000d0000006a21000006010000080a00001e010000964c00000b000000e4010000ba04000009030000de0200000d0b0000af24000090020000771d00000b000000220100006301000001010000a00100000c0000009f2b0000e40100005a0a0000620700005b0400008e0d00002c03000006010000289b0000a80c0000ef150000a60100004c2000000d000000cf4100003a520000894b0000718d000092360000060100002915000063040000bc1700002201000076010000ef100000fe010000060100001a090000504e000046010000000200009913000006010000289b00000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000b00000022010000060100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000733e0561f29a842bf3ff640f3ac9fa328f695535458d152549c9dc5db489ad2f0c0000000000000000030000000000000c000000000000000600000000000000000c00000000000051c4000000000000000400000000000000580000000000000e00000000000000
exit 0
```

## The figures

`model/m20_card.py` on both records, M20's and this one:

```
$ python3 -I model/m20_card.py
== research/runs/M20-card.md: NVIDIA L40S, compute capability 8.9, 46068 MiB of memory; 15 CPUs (AMD EPYC-Genoa Processor); the card's check passed
   the full request, 1024 positions at a piece of 2^28: 27 lookup arguments, 1 sumchecks of cut domains; the reply the request file's, accepted natively for R, SP1's compressed proof VERIFIED on the card's machine and on the laptop (SP1 6.10.0, its circuit version v6.1.0), its public values the claim, C and the sizes
   the witness (measured, on the CPUs): the forward pass of crates/model 4.841 s; the cells and the products' outputs 23.245 s; the uses of the tables' rows 101.899 s; the table of exceptions 0.006 s; in all 130.007 s
   the proof by phase (measured): commitment of the request 29.294 s; the trees' leaves 92.370 s; lookup arguments 5.604 s; zero-checks 115.810 s; products 4.482 s; batching 3.397 s; opening of the request 7.913 s; opening of R 6.433 s; in all 265.368 s
   of which on the host, in the card's passes (measured): columns made 14.098 s; columns to the card 2.056 s; trees 22.863 s; inputs laid out 87.907 s; inputs to the card 4.343 s; the sides 0.001 s
   R's commitment, once per model, 19.624 s and its values 1.342 s (not part of a request); the verifier natively 0.254 s; the proof 6,295,904 bytes; the card's peak 32,883 MB of 47,676 MB; the process's peak 40,707.4 MB
   the verifier's gas in SP1's executor on the laptop (measured): 238,388,162 reported, 247,129,191 with the input rows SP1's report leaves out (derived), with the lookup arguments in one tree an argument (the form the slice's verifier runs since Q35), at a piece of 2^28: 0.82 of D-024's line (3.00 x 10^8 PGU) in this form and at this piece
   on the CPUs (measured, their sum derived): the witness and the host's work inside the card's passes, 261.275 s, 66.1 % of the witness and the proof; the rest, 134.101 s, the card's work and what waits for it, with the CPUs' work that the passes do not time apart (the products' sumchecks among it)
   beside item 14's plan at 2^28 (model/item14_plan.py, projected): 14 lookup arguments, 27 here; the verifier's gas 105,341,437 PGU, 2.35 times it here with the input rows; the proof 6,038,064 bytes, 1.04 times it here
   beside M16's projection for this card, one tree a lookup argument (model/m16_cards.py, projected): the tensor proof 15.57 s, SP1's own part 13.91 s, 1,114 times serving; here 25.4, 3.10 and 14.9 times those
   SP1's compressed proof of it on the card (measured): 43.179 s, its key's set-up 14.356 s once per program; 9.8 % of the request's time
   the control: SP1's smallest compressed proof took 1.604 s on this machine, 0.999 times the 1.606 s of M12's third machine, whose serving time the multiple divides by (both measured; the multiple is not changed by it), and 0.897 times the 1.788 s of M16's L40S, whose units M16's projection takes
-- the request on this L40S: the witness and the proof 395.376 s, and SP1's part 43.179 s: 438.555 s; serving 0.026460 GPU-seconds a reply (measured, M12's third machine, another machine with an L40S); 16,575 times serving (derived), over the goal of 10,000
== research/runs/M21-card.md: NVIDIA H200, compute capability 9.0, 143771 MiB of memory; 15 CPUs (Intel(R) Xeon(R) Platinum 8468); the card's check passed
   the full request, 1024 positions at a piece of 2^28: 27 lookup arguments, 1 sumchecks of cut domains; the reply the request file's, accepted natively for R, SP1's compressed proof VERIFIED on the card's machine and on the laptop (SP1 6.10.0, its circuit version v6.1.0), its public values the claim, C and the sizes
   the witness (measured, on the CPUs): the forward pass of crates/model 5.831 s; the cells and the products' outputs 24.314 s; the uses of the tables' rows 119.476 s; the table of exceptions 0.008 s; in all 149.642 s
   the proof by phase (measured): commitment of the request 32.203 s; the trees' leaves 103.628 s; lookup arguments 2.868 s; zero-checks 131.912 s; products 5.292 s; batching 3.012 s; opening of the request 8.156 s; opening of R 7.679 s; in all 294.785 s
   of which on the host, in the card's passes (measured): columns made 14.068 s; columns to the card 3.475 s; trees 27.733 s; inputs laid out 97.745 s; inputs to the card 10.128 s; the sides 0.001 s
   R's commitment, once per model, 23.885 s and its values 1.434 s (not part of a request); the verifier natively 0.251 s; the proof 6,295,904 bytes; the card's peak 32,883 MB of 150,121 MB; the process's peak 41,142.8 MB
   the verifier's gas in SP1's executor on the laptop (measured): 238,388,162 reported, 247,129,191 with the input rows SP1's report leaves out (derived), with the lookup arguments in one tree an argument (the form the slice's verifier runs since Q35), at a piece of 2^28: 0.82 of D-024's line (3.00 x 10^8 PGU) in this form and at this piece
   on the CPUs (measured, their sum derived): the witness and the host's work inside the card's passes, 302.792 s, 68.1 % of the witness and the proof; the rest, 141.635 s, the card's work and what waits for it, with the CPUs' work that the passes do not time apart (the products' sumchecks among it)
   beside item 14's plan at 2^28 (model/item14_plan.py, projected): 14 lookup arguments, 27 here; the verifier's gas 105,341,437 PGU, 2.35 times it here with the input rows; the proof 6,038,064 bytes, 1.04 times it here
   beside M16's projection for this card, one tree a lookup argument (model/m16_cards.py, projected): the tensor proof 13.33 s, SP1's own part 14.79 s, 2,752 times serving; here 33.3, 2.79 and 17.3 times those
   SP1's compressed proof of it on the card (measured): 41.334 s, its key's set-up 12.078 s once per program; 8.5 % of the request's time
   the control: SP1's smallest compressed proof took 1.653 s on this machine, 0.619 times the 2.669 s of M16's H200 (both measured), whose units M16's projection takes; the serving time is the benchmark's (asserted), of a machine this project did not run, so no serving run of this project is set beside this H200
-- the request on this H200: the witness and the proof 444.427 s, and SP1's part 41.334 s: 485.761 s; serving 0.010218 GPU-seconds a reply (asserted: the inference-proofs benchmark, release v1.0, 4 Dec 2026; not reproduced); 47,538 times serving (derived), over the goal of 10,000
== B's stop rule (D-025), GPT-2 124M over 20,000 times serving on every card timed: not met on the cards timed so far (the L40S 16,575 times; the H200 47,538 times)
== GPU-hours of items 14 and 15 (derived from the records' MACHINE lines: each machine from its creation to its release, as the laptop's clock read them; not a billed figure): NVIDIA L40S 0.370 (none, research/runs/M20-card.md); NVIDIA L40S 0.101 (none, research/runs/M20-card.md); NVIDIA L40S 0.099 (none, research/runs/M20-card.md); NVIDIA L40S 0.403 (card1, research/runs/M20-card.md); NVIDIA H200 0.042 (none, research/runs/M21-card.md); NVIDIA H200 0.148 (none, research/runs/M21-card.md); NVIDIA H200 0.596 (card1, research/runs/M21-card.md); in all 1.758 of the cap of 10 (research/runs/M20-card.md 0.972, research/runs/M21-card.md 0.786)
```
