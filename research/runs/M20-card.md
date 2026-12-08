# Record of milestone M20: GPT-2 124M's full request with build B on one L40S

**State, 8 Dec 2026: done, on one rented L40S.** Milestone M20 is the fourth of roadmap item 14
([`../../plan/ROADMAP.md`](../../plan/ROADMAP.md); the plan is section 12 of
[`../../docs/07-stage4-build-b.md`](../../docs/07-stage4-build-b.md)). It proves GPT-2 124M's full request
`tests/requests/gpt2-512x512.txt`, 512 + 512 tokens, with build B on one rented L40S: the passes of
`crates/tensor-card` on the card, the witness and the rest of the prover on 15 of the machine's CPUs, then SP1's
compressed proof of the whole request's verifier (`crates/tensor-model-guest`, M19's guest program) made on the same
card, and that proof verified on the laptop by SP1 6.10.0's verifier. Its exit test is the exit test of items 14 and
15 on a card: items 1, 2, 3, 5 and 7 here. Item 4, the tamper cases, is M19's: they are cases of the verifier and of
the guest program this card's proof is checked by, and both are M19's, unchanged (the program's SHA-256 below is the
one of M19's record); none was tried on this card's proof. Item 6, the laptop's memory, is M19's too.

GPU-hours: 0.972 for this record's four machines (derived, the MACHINE lines below), of the maintainer's cap of 10
for items 14 and 15; M21's record, which follows, gives both records' together. Only GPT-2 124M, as the maintainer
decided on 8 Dec 2026. No rental provider is named here and no price is given (D-014).

No security claim is made for anything in this record. VERIFIED means that SP1's verifier accepts the proof for the
program it names and that the public values are the claim, C and the model's sizes. Nothing here says that the tensor
proof, a digest or a check is sound or secure, and no parameter is claimed to give any level of security. The card's
times are set beside serving on a card of the same model only, and beside no other system.

Every number below is graded:
- **measured**, with its command in the sections after the summary;
- **derived** by `model/m20_card.py` from the RESULT lines of this record, with the serving time of M12's third
  machine (measured, another machine with an L40S) and SP1's smallest proof there (measured);
- **projected**: the plan's figures (`model/item14_plan.py`), set beside the measured ones.

## What was found

**The exit test passed on the L40S** (items 1, 2, 3, 5 and 7; the card's section and the laptop's below). The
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
5. **The control.** SP1's smallest compressed proof took 1.604 s on this machine (measured), 0.999 times the 1.606 s
   of M12's third machine (derived), the machine with an L40S whose serving time the multiple divides by, and 0.897
   times the 1.788 s of M16's L40S, whose unit times M16's projection takes. The control does not change the
   multiple; it shows that this machine and M12's third made that proof in the same time, to within 0.1 %, and nothing
   about the CPUs, on which most of the request's time was spent here.
7. **The figures**, from `model/m20_card.py` (the last section).

Items 4 and 6 are M19's: the tamper cases are of the verifier and the guest program that checked this proof, both
M19's and unchanged, and none was tried on this card's proof; the laptop's memory is the laptop's.

**The full request on the L40S** (measured, one run, the prover bound to 15 CPUs; derived by `model/m20_card.py`):

| | The full request, 512 + 512 tokens, a piece of 2^28 | Grade |
|---|---|---|
| Lookup arguments, each one tree (Q35's form); sumchecks of cut domains | 27; 1 | derived |
| The witness, on the CPUs | 130.007 s | measured |
| The proof: the card's passes, and the host's work inside them | 265.368 s | measured |
| The request: the witness and the proof | 395.376 s | measured |
| Of it on the CPUs: the witness and the host's work inside the card's passes | 261.275 s, 66.1 % | measured; derived |
| SP1's compressed proof of the guest's run, on the card; its key's set-up, once a program | 43.179 s, 9.8 % of the total; 14.356 s | measured; derived |
| The request with SP1's part | 438.555 s | derived |
| The serving time of a reply on an L40S, M12's third machine | 0.026460 GPU-seconds | measured |
| The control: SP1's smallest proof here, and on M12's third machine | 1.604 s and 1.606 s, 0.999 times | measured; derived |
| The request over the serving time | 16,575 times serving | derived |
| `R` of the whole file, committed once a model, apart | 19.624 s | measured |
| The proof; SP1's compressed proof | 6,295,904 bytes; 1,276,835 bytes | measured |
| The card's peak memory; the process's | 32,883 MB of 47,676 MB; 40,707.4 MB | measured |
| The guest's prover gas: as SP1 reports it; with the input rows it leaves out | 238,388,162 PGU; 247,129,191 PGU | measured; derived |

- **The multiple is of one request proved alone, on 512 + 512 tokens**, over the serving time measured on M12's third
  machine, which has an L40S, with the control above beside it. It is over the goal of 10,000 times and under B's
  line of 20,000 times. B's stop rule reads the line on every card timed: with this card under it, the rule is not
  met, whatever the H200 of item 15 gives (milestone M21).
- **The CPUs' part.** Of the request's witness and proof, 66.1 % was work on the machine's CPUs: the witness, whose
  largest part is the uses of the tables' rows (101.899 s), and the host's work inside the card's passes, whose
  largest part is laying out, on the CPUs, the inputs each lookup argument's leaves read (`CardEngine::leaves`,
  "inputs laid out", 87.907 s of the trees' leaves' 92.370 s). The rest, 134.101 s, is the card's work and what
  waits for it, with the CPUs' work that the passes do not time apart, the products' sumchecks among it (the phase
  "products", 4.482 s in all); the card's own time was not taken apart from it.
- **Beside the projections** (projected; `model/m20_card.py` sets them beside the run). Item 14's plan at 2^28 has 14
  lookup arguments, the verifier's gas 105,341,437 PGU and the proof 6,038,064 bytes: here 27 arguments, since a
  lookup's leaves cover its domain's padded side (M19), the gas 2.35 times the plan's and the proof 1.04 times. M16's
  projection for an L40S, in the same form, has the tensor proof at 15.57 s, SP1's own part at 13.91 s and 1,114
  times serving: here 25.4, 3.10 and 14.9 times those, on a machine whose control took 0.897 times M16's L40S's.
  M16's projection timed the passes alone, on synthetic input, and put the witness and the work its bench did not
  time on the card at the serving run's share of its peak rates; here the witness and part of each pass ran on the
  CPUs.
- **The gas is of one tree a lookup argument, at a piece of 2^28**: 247,129,191 PGU with the input rows, 0.82 of
  D-024's line in that form and at that piece (derived). As the maintainer decided on 8 Dec 2026, D-024's line does
  not stop items 14 and 15: the gas is recorded with its form and its piece.
- **No security claim**, as above. The CPU's and the card's times predict nothing for other cards.

## What was not measured, and what is left open

- **One run.** The full request was proved once on one L40S, and SP1's proof made once. Nothing was repeated, so no
  spread of the times is known.
- **Another machine's serving time.** The serving time is of M12's third machine, measured with vLLM on 28 Nov 2026;
  no serving run was made on this machine. The control sets this machine's SP1 proof beside that machine's, not its
  CPUs, on which 66.1 % of the request's time was spent.
- **The card's time was not taken apart** from what waits for it: each phase was timed as a whole, with the host's
  work inside it; the kernels were not timed one by one.
- **The witness stays on the CPUs.** No part of it ran on the card, nor the laying out of the lookups' inputs; how
  much of the 66.1 % a card would take was not measured.
- **The tamper cases** are M19's, on M18's request at a piece of 2^22, and say nothing about changes that were not
  tried; none was tried on this card's proof.
- **Gemma 3 270M** was not proved on a card: the maintainer decided on 8 Dec 2026 that it follows later.
- **No security claim**, as above.

## What was built

| Part | Where | What it is |
|---|---|---|
| The prover's passes behind a trait | `crates/tensor/model-prove/src/engine.rs` (`Engine`, `Cpu`, `prove_with`) | the commitment of a vector given a column at a time, a lookup argument's leaves and tree, a domain's zero-check, the batching and the opening; `Cpu` is the CPU prover's own passes, unchanged, and `prove` is `prove_with` with `Cpu` |
| The witness's parts at once | `crates/tensor/model-prove/src/witness.rs` | the embedding, each block and the head, each started from `crates/model`'s residual stream before it, run at once when the store is in memory, one at a time with M19's mapped store |
| The card's passes | `crates/tensor-card` (a workspace of its own, without SP1): `include/card/` (every kind of domain's relations, written again from `crates/tensor/full` and `crates/tensor/model`, and the passes over them, on the field of `crates/tensor-gpu/include/zk/`), `ffi/host.cpp`, `cuda/card.cu`, `src/engine.rs` (`CardEngine`) | one source compiled for the host by `cc` and for the card by NVIDIA's compiler (the feature `cuda`, on a rented machine only), both giving one table of functions (`include/card/api.h`), from which `CardEngine` makes the passes of `Engine`; the commitment's Poseidon2 tree, the transcript and the products' sumchecks stay on the CPU |
| The card's check | `crates/tensor-card/tests/relations.rs`, `tests/engine.rs` | every kind's relations held to the Rust at random points; whole proofs made with the table held to the CPU prover's word for word, on the synthetic models at pieces that cut domains and on GPT-2's request of 16 + 16 tokens |
| The commands | `crates/tensor-host/src/card.rs` (features `card-host`, `card`, `cuda`) | `tensor card-prove` (the request proved with the card's passes, its store in memory), `card-sp1-prove` (SP1's compressed proof of the whole request's verifier, with SP1's CUDA prover under `cuda`) and `card-sp1-verify` (SP1 6.10.0's verifier on it) |
| The kit | `scripts/m20-paths.sh`, `m20-bundle.sh`, `m20-gpu.sh`, `m20-local.sh`, `tests/m20/test_scripts.py`, `model/m20_card.py`, `tests/stage4/test_m20_card.py` | what goes to a rented machine and nothing else; the bundle, with the machine's build rehearsed from it on the laptop; the run on the card, the card's check before any time; the laptop's checks; the figures of a record |

Neither recorded program changed, nor any guest program: the whole request's verifier is M19's guest program, with
M19's key (the machine's `model-program.txt` below). Nothing under `crates/claim` changed.

## How to read it

- The lines under `## Card 1: NVIDIA L40S` are those the card's run saved (`scripts/m20-gpu.sh`, its results'
  files), copied without change but for the machine's paths; those under `## The laptop` are the laptop's commands on
  the card's files. `model/m20_card.py` reads both and refuses a record whose figures do not hold together
  (`tests/stage4/test_m20_card.py` changes copies of made-up records and checks that each change is refused).
- The MACHINE lines are the laptop's clock at the machine's creation and at its release.

## How it was run

- **The code.** Commit `d806630` of this milestone's branch: the passes of the whole request's prover on a card, the
  card's commands and the kit (`dd137d5`, "What was built"), and a fix of the kit. The build on an H200 of milestone
  M21, rented before this L40S, had stopped at once: `crates/tensor/prove/Cargo.toml` declares the example `counts`,
  and the bundle lacked its file, which cargo looks for even when it builds no example. Since `d806630`,
  `scripts/m20-paths.sh` holds the example's folder, `tests/m20/test_scripts.py` checks that every target a manifest
  of the bundle declares has its file there, and `scripts/m20-bundle.sh` builds `crates/tensor-host` and
  `crates/tensor-card`'s tests from the bundle's archive alone, offline, as the machine does. On the laptop
  `scripts/m20-bundle.sh` ran `scripts/m20-local.sh`, which passed, then that build, and wrote
  `out/m20/m20-bundle.tar`: 151,971,840 bytes, SHA-256
  `81aa090073e5112b66d2e60d8585f09c02a3430a759582803d00b001de0ad1bf`, the bundle that M21's third H200 ran before
  this L40S. Its line of the whole request's verifier is the one of M19's record: the guest program is M19's,
  unchanged.
- **The machine.** A rented virtual machine with one L40S, 16 CPUs of which the run took 15, 94 GiB of memory and
  200 GiB of disk, with Ubuntu 24.04, NVIDIA's driver 570 and CUDA 12.8. Before the bundle was copied to it, commands
  outside this repository checked the card and its compute capability, nvcc, the CPUs, the memory, the disk, and that
  the hosts M5's set-up downloads from answered. The bundle was copied in eight parts at once, joined on the machine,
  and its SHA-256 compared there; the run started with:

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
- **What did not go as planned.** The first L40S never started: it stayed in its provider's loading state for 22
  minutes, never took a connection, and was released at the helper's limit. Two more were refused for want of free
  cards before they were scheduled, after about six minutes each. The H200 of item 15 could be had at once and was
  proved first, with the same code (milestone M21, whose record follows this one); this L40S was rented once the
  H200's run had ended. All four L40S machines count in the GPU-hours.
- Nothing of the rental but its GPU-hours is in this record (D-014).

## The machines

One line a rented machine: the laptop's clock (UTC) when the command that created it was sent, and once the command
that released it had returned; `run` names the card's section of its run, or `none`. `model/m20_card.py` derives the
GPU-hours from these lines, and from those of M21's record when it is there: 0.972 here, of the cap of 10 that the
maintainer set for items 14 and 15 (derived; not a billed figure).

```
MACHINE card="NVIDIA L40S" created=2026-12-08T10:06:49Z released=2026-12-08T10:29:00Z run=none
MACHINE card="NVIDIA L40S" created=2026-12-08T10:40:14Z released=2026-12-08T10:46:17Z run=none
MACHINE card="NVIDIA L40S" created=2026-12-08T10:46:42Z released=2026-12-08T10:52:37Z run=none
MACHINE card="NVIDIA L40S" created=2026-12-08T11:57:37Z released=2026-12-08T12:21:47Z run=card1
```

## Card 1: NVIDIA L40S

The steps of the run as its log `m20-gpu.log` dates them (UTC):

```
== 2026-12-08T12:01:23Z the bundle
commit: d806630ac7a0b2cb6fc08aea40180e2a976f2a27
== 2026-12-08T12:01:23Z the card
== 2026-12-08T12:01:57Z the CPUs and the memory
== 2026-12-08T12:01:57Z SP1's set-up and the control: SP1's smallest compressed proof, through the scripts of milestone M5
== 2026-12-08T12:05:58Z the build: the guest programs of the bundle, crates/tensor-host with the card's passes for sm_89
== 2026-12-08T12:08:23Z the card's check: its passes against the CPU prover, word for word
== 2026-12-08T12:11:57Z the full request at a piece of 2^28, the card's passes, 15 CPUs
== 2026-12-08T12:18:56Z SP1's compressed proof of the whole request's verifier, on the card
== 2026-12-08T12:19:55Z SP1's verifier on this machine's CPU
M20 GPU DONE (2026-12-08T12:19:58Z)
```

The machine's `card.txt`, `cpus.txt`, `nvcc.txt`, `build.txt` and `model-program.txt`:

```
name, compute_cap, memory.total [MiB], driver_version, clocks.max.sm [MHz], clocks.max.memory [MHz], power.limit [W], pcie.link.gen.max, pcie.link.width.max
NVIDIA L40S, 8.9, 46068 MiB, 570.211.01, 2520 MHz, 9001 MHz, 350.00 W, 4, 16
CPUS n=15 list=0,1,2,3,4,5,6,7,8,9,10,11,12,13,14 allowed=16 model="AMD EPYC-Genoa Processor" memory_kib=98873380
DISK free_kib=180000132
Cuda compilation tools, release 12.8, V12.8.93
Build cuda_12.8.r12.8/compiler.35583870_0
NVCC card.cu sm_89 built in 33 s
cargo 1.99.0 (5f94df478 2026-08-27)
rustc 1.99.0 (b940084d7 2026-09-28)
BUILD sm_89 build_s=142 tensor_sha256=b6f6c18d87417ccb52504e0696a0e10a2d378f9d3c7ee0ed7d6c2ac496a291eb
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
RESULT prove prover=cuda kind=compressed mode=checked prompt=4 reply=5 weights_bytes=5944 hints_bytes=8144 cycles=not-counted gas=not-counted client_s=0.732 setup_s=13.968 prove_s=1.604 sp1_verify_s=0.047 peak_rss_bytes=40927232 gpu_server_peak_rss_bytes=12532031488 proof_bytes=1272703 public_values_bytes=134 vkey=0x00367bc866312a25d0d138a577695815130880f4ba811b03f1c12ae7b6dada82 requests=1
VERIFIED
CONTAINER proof=smallest samples=3 mean_cpus=1.26 periods=0 throttled_periods=0 throttled_s=0.000
GPU RUN DONE: 1 proof(s) made and verified, 21 s
```

The card's check (`check.txt`), its passes against the CPU prover:

```
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test the_tables_passes_give_the_cpus_proof_on_the_synthetic_models ... ok
test the_tables_passes_give_the_cpus_proof_on_gpt2_at_16_and_16 has been running for over 60 seconds
test the_tables_passes_give_the_cpus_proof_on_gpt2_at_16_and_16 ... ok
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 121.56s
test every_kind_of_gpt2_and_of_the_synthetic_models_gives_the_rusts_terms ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
CHECK exit=0 wall_s=214
```

The full request (`full.txt`, `tensor card-prove` under `/usr/bin/time -v`):

```
RESULT card_witness T=1024 piece=28 part="the forward pass of crates/model" seconds=4.841
RESULT card_witness T=1024 piece=28 part="the cells and the products' outputs" seconds=23.245
RESULT card_witness T=1024 piece=28 part="the uses of the tables' rows" seconds=101.899
RESULT card_witness T=1024 piece=28 part="the table of exceptions" seconds=0.006
RESULT card_phase T=1024 piece=28 phase="commitment of the request" seconds=29.294
RESULT card_phase T=1024 piece=28 phase="the trees' leaves" seconds=92.370
RESULT card_phase T=1024 piece=28 phase="lookup arguments" seconds=5.604
RESULT card_phase T=1024 piece=28 phase="zero-checks" seconds=115.810
RESULT card_phase T=1024 piece=28 phase="products" seconds=4.482
RESULT card_phase T=1024 piece=28 phase="batching" seconds=3.397
RESULT card_phase T=1024 piece=28 phase="opening of the request" seconds=7.913
RESULT card_phase T=1024 piece=28 phase="opening of R" seconds=6.433
RESULT card_host T=1024 piece=28 part="columns made" seconds=14.098
RESULT card_host T=1024 piece=28 part="columns to the card" seconds=2.056
RESULT card_host T=1024 piece=28 part="trees" seconds=22.863
RESULT card_host T=1024 piece=28 part="inputs laid out" seconds=87.907
RESULT card_host T=1024 piece=28 part="inputs to the card" seconds=4.343
RESULT card_host T=1024 piece=28 part="the sides" seconds=0.001
RESULT card_prove T=1024 P=512 R=512 piece=28 table=card card="NVIDIA L40S" card_memory_MB=47676 card_peak_MB=32883 threads=15 arguments=27 cut_sumchecks=1 R_values_s=1.342 witness_s=130.007 commit_R_s=19.624 proof_s=265.368 request_s=395.376 verify_native_s=0.254 proof_bytes=6295904 proof_sha256=ee299cfa756d05676930ed50d2b7f7633b2202dfbf79a218b7b2dcdf2fa06859 peak_rss_MB=40707.4
RESULT card_claim T=1024 piece=28 accepted=yes reply_equal_request=yes reply_tokens=512 outputs_equal_crates_model=yes R=96361072cd714a5d92d06515d21a634db86b13127fc73b3372464f015e687777 C=733e0561f29a842bf3ff640f3ac9fa328f695535458d152549c9dc5db489ad2f claim_bytes=4162 claim_sha256=7e53218f0efec1385ae9044d00ba3e3f39a27cc73b62df4955520cfa8c8fdec4
	Elapsed (wall clock) time (h:mm:ss or m:ss): 6:59.36
	Maximum resident set size (kbytes): 39753364
```

SP1's compressed proof of the whole request's verifier on the card (`sp1-full-N.txt`), and SP1's verifier on the
machine's CPU (`sp1-verify.txt`):

```
(sp1-full-1.txt)
RESULT card_sp1_client backend=cuda client_s=0.636
RESULT card_sp1_prove backend=cuda kind=compressed setup_s=14.356 prove_s=43.179 proof_bytes=1276835 proof_sha256=9ffd3df2bf5071638c1d39128d7bb8436dc54b64bf7df345aaec11e6b199ffdb public_values_bytes=4266 public_values_equal_claim_C_sizes=yes
	Elapsed (wall clock) time (h:mm:ss or m:ss): 0:58.56
	Maximum resident set size (kbytes): 188920
RESULT card_sp1_verify kind=compressed sp1_version=v6.1.0 vkey=0x006026f00cafeb4d7e7cb89f2abed521b071bbafb50aaf95f43d7b5d8b9183f5 proof_bytes=1276835 proof_sha256=9ffd3df2bf5071638c1d39128d7bb8436dc54b64bf7df345aaec11e6b199ffdb verify_s=0.047 verdict=VERIFIED public_values_equal_claim_C_sizes=yes
```

## The laptop

The laptop's commands on the card's files, at the commit of the bundle:

```
$ crates/tensor-host/target/release/tensor model-root out/gpt2-int.bin
RESULT model_root R=96361072cd714a5d92d06515d21a634db86b13127fc73b3372464f015e687777 sha256=9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a file_bytes=128057104 elements=134217728 log_n=27 columns=8 values_s=0.600 commit_s=15.879 peak_rss_MB=5280.0 sizes=12,768,12,6,3072,50257,1024,22528,14
exit 0
$ crates/tensor-host/target/release/tensor card-sp1-verify out/gpt2-int.bin out/m20/run-l40s/files/results/full.claim out/m20/run-l40s/files/results/full.proof out/m20/run-l40s/files/results/full.sp1
RESULT card_sp1_verify kind=compressed sp1_version=v6.1.0 vkey=0x006026f00cafeb4d7e7cb89f2abed521b071bbafb50aaf95f43d7b5d8b9183f5 proof_bytes=1276835 proof_sha256=9ffd3df2bf5071638c1d39128d7bb8436dc54b64bf7df345aaec11e6b199ffdb verify_s=0.028 verdict=VERIFIED public_values_equal_claim_C_sizes=yes
exit 0
$ crates/tensor-host/target/release/tensor model-guest out/gpt2-int.bin out/m20/run-l40s/files/results/full.claim out/m20/run-l40s/files/results/full.proof
RESULT model_guest T=1024 stop=0 stage="read" exit=0 cycles=1394 gas=4257 gas_of_stage=4257 poseidon2=0 sha_compress=1 public_values_bytes=0 wall_s=0.0
RESULT model_guest T=1024 stop=1 stage="claim" exit=0 cycles=66690790 gas=61248626 gas_of_stage=61244369 poseidon2=261 sha_compress=8 public_values_bytes=0 wall_s=1.0
RESULT model_guest T=1024 stop=2 stage="lookup arguments" exit=0 cycles=87736800 gas=80844303 gas_of_stage=19595677 poseidon2=37723 sha_compress=8 public_values_bytes=0 wall_s=1.3
RESULT model_guest T=1024 stop=3 stage="zero-checks" exit=0 cycles=148903322 gas=137634188 gas_of_stage=56789885 poseidon2=64047 sha_compress=8 public_values_bytes=0 wall_s=2.2
RESULT model_guest T=1024 stop=4 stage="products" exit=0 cycles=162387765 gas=149740258 gas_of_stage=12106070 poseidon2=68001 sha_compress=8 public_values_bytes=0 wall_s=2.4
RESULT model_guest T=1024 stop=5 stage="batching" exit=0 cycles=215950331 gas=201215801 gas_of_stage=51475543 poseidon2=68179 sha_compress=8 public_values_bytes=0 wall_s=3.2
RESULT model_guest T=1024 stop=6 stage="opening of the request" exit=0 cycles=232297837 gas=225085873 gas_of_stage=23870072 poseidon2=139553 sha_compress=10970 public_values_bytes=0 wall_s=3.6
RESULT model_guest T=1024 stop=7 stage="opening of R" exit=0 cycles=243663461 gas=238388162 gas_of_stage=13302289 poseidon2=210927 sha_compress=11848 public_values_bytes=4266 wall_s=3.8
RESULT model_guest public_values_bytes=4266 begin_with_claim=yes equal_claim_C_sizes=yes public_values=030000000200000096361072cd714a5d92d06515d21a634db86b13127fc73b3372464f015e6877770a000000696e74677074322d76310100000000020000d00100005267000054050000060100006e1b00007b010000a94400000b00000022010000bc9c00003c1800007b01000006010000831a00005f01000001010000140d00006c1900001e010000b7220000f8030000541200001f0100005f020000fd0300000d0000005f05000026020000881f000067140000a1020000310200009701000024030000e00200007b01000006010000289b00000b000000db0100006a02000006010000622e00005d0d0000ff010000890d0000a1020000540b000040040000251b000022010000d20900001303000006010000f54200000b0000002a770000de02000069600000220100005b0400005d860000900200007a050000571400000d0000001430000001010000ec5f0000910300001e010000f00b00001f0100000101000034060000fb0600000b000000ef02000006010000853500000b000000220100009f1000005e0200003d3b000049010000960d00007f0900000d000000ac0c0000fd3100001f01000001010000b2190000040100001e0100007c0600000b000000ef02000001010000326300001e0100004c2000000b00000022010000d0010000a80c0000591a00008c1b00003f010000670d0000241800001c010000b107000006010000bc050000101e00001c0100008e1300004901000006010000360500001e01000006010000660200000d000000226a0000fc010000f78500000601000025120000aa030000cb0400001302000046010000de0200001e010000970200003b1b000026020000785300000d000000a27300003f01000006010000cb1d0000c70600001e01000006010000aa1e0000e10100000f030000a70100001c01000020000000824200009a090000351e0000a00100001b0f000097020000bd180000a60100001202000057020000df7600001c010000aa0400000d0000007106000006010000bd180000de2900003f010000010100007a05000057020000df7600007b01000006010000e0020000911e00000b00000063040000ba0400001e0100000601000043a600002e07000006010000911e0000d3010000130b0000050200007d0600000b0000000b020000060100008242000075450000cc080000db01000006010000d4450000fc040000de11000001000000712d000059010000b10d00001c010000a116000006010000134f0000a5060000ad07000084a700000d0000006e010000280000007c0300000b0200002902000013020000d1010000dd1900000b000000000e0000a1020000ee0200009701000050080000760600000d0000006e0100002800000026020000060100003b2000001f01000068020000fd0300006a02000006010000000c0000ad6d00000b00000022010000c2020000460100003a010000cc010000b3020000b10d000001000000cb100000fb0a000007000000186a0000270a0000c6000000dc000000dc000000dc0000006b9100002f350000060100004c0600001e01000001010000470500001e0100004a0c00000b00000089010000e81900006302000006010000470500003e010000a51900000e0200003b3e0000c6000000dc000000dc000000dc0000006302000097010000e70e000019000000c6000000dc000000dc000000dc000000dc000000dc000000dc000000dc000000a105000091020000c6000000dc000000dc000000dc000000a80900001c03000091020000c6000000dc000000dc000000dc00000049010000c40700001f010000e70e000019000000c6000000dc000000dc000000dc000000dc000000dc000000dc000000dc000000a8090000ed3d0000c4070000c6000000dc000000dc000000dc000000a1050000e85600001c010000310900004901000006010000e2570000b01400001900000001010000612b00000b000000a0050000152b0000942d00000b000000010100007a050000270e0000f36b00000b000000de020000718d00000b0000002a1d00001f0100000101000006170000474d00000b00000001010000826d00005f01000080360000173500000b00000001010000cd020000f51700004c1800000b000000b6160000275f00000b00000092180000398900000b00000001010000870f00001e01000006010000484b00000b000000220100002a4f0000c11c00008901000013120000410100000b0000003a010000cc0200000d0e00001c010000f1040000eb0600000601000000170000ca0200009d2300009702000094120000ca0800003f010000e7a200000d0000002a120000950200001f010000a2020000431200009e020000750400000601000005050000220100000a090000730c00006e030000900700001f01000006010000241800000d000000ea03000006010000e30d000047080000ba250000000500001e0600003e0e0000a304000013030000ff01000082030000090800001f0100000101000095050000a4050000551400007bad00000d0000007f01000023160000f30300001f010000bc19000094440000a60100000601000061060000220100007c060000a6010000060100002c2400000d0000006a21000006010000080a00001e010000964c00000b000000e4010000ba04000009030000de0200000d0b0000af24000090020000771d00000b000000220100006301000001010000a00100000c0000009f2b0000e40100005a0a0000620700005b0400008e0d00002c03000006010000289b0000a80c0000ef150000a60100004c2000000d000000cf4100003a520000894b0000718d000092360000060100002915000063040000bc1700002201000076010000ef100000fe010000060100001a090000504e000046010000000200009913000006010000289b00000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000b00000022010000060100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000733e0561f29a842bf3ff640f3ac9fa328f695535458d152549c9dc5db489ad2f0c0000000000000000030000000000000c000000000000000600000000000000000c00000000000051c4000000000000000400000000000000580000000000000e00000000000000
exit 0
```

## The figures

`model/m20_card.py` at this record's commit, before M21's record was added; M21's record gives its output on
both records:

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
== B's stop rule (D-025), GPT-2 124M over 20,000 times serving on every card timed: not met on the cards timed so far (the L40S 16,575 times)
== GPU-hours of items 14 and 15 (derived from the records' MACHINE lines: each machine from its creation to its release, as the laptop's clock read them; not a billed figure): NVIDIA L40S 0.370 (none, research/runs/M20-card.md); NVIDIA L40S 0.101 (none, research/runs/M20-card.md); NVIDIA L40S 0.099 (none, research/runs/M20-card.md); NVIDIA L40S 0.403 (card1, research/runs/M20-card.md); in all 0.972 of the cap of 10
```
