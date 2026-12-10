# Record of milestone M25: serving measured on one H200, and the full request proved on the same machine

**State, 8 Dec 2026: done, on one rented H200.** Milestone M25 is roadmap item 19
([`../../plan/ROADMAP.md`](../../plan/ROADMAP.md); the plan is section 13 of
[`../../docs/07-stage4-build-b.md`](../../docs/07-stage4-build-b.md)). Milestone M21 proved GPT-2 124M's full request
`tests/requests/gpt2-512x512.txt`, 512 + 512 tokens, with build B on one H200, and divided its time by the
benchmark's serving time for an H200, which is asserted and had no control. This milestone measures both halves on
one machine: the request proved with the build of milestones M22 to M24 (the lookups' inputs read on the card, the
lighter guest), then GPT-2 124M served on the same card with the method of
[`serving-time.md`](serving-time.md), as M12's third machine was measured. Its exit: the H200's multiple, a measured
time over a measured time.

GPU-hours: 0.634 for this record's machine (derived, the MACHINE line below); 1.509 for items 16 to 19 together, of
the maintainer's cap of 4. Only GPT-2 124M. No rental provider is named here and no price is given (D-014).

No security claim is made for anything in this record. VERIFIED means that SP1's verifier accepts the proof for the
program it names and that the public values are the claim, C and the model's sizes. Nothing here says that the tensor
proof, a digest or a check is sound or secure, and no parameter is claimed to give any level of security. The card's
times are set beside serving on the same card only, and beside no other system.

What was served is the float GPT-2 124M in bfloat16 with vLLM 0.11.0, untuned; what was proved is the integer GPT-2
124M of `SPEC-0003`: the same architecture and size, other arithmetic.

Every number below is graded:
- **measured**, with its command in the sections after the summary;
- **derived** by `model/m25_h200.py` (and, for the guest's gas and SP1's step, `model/m24_guest.py`) from the lines
  of this record;
- **asserted**: the benchmark's serving time for an H200, 0.010218 GPU-seconds, which this project did not
  reproduce.

## What was found

| | M21, another machine with an H200 | This run | Grade |
|---|---|---|---|
| The witness | 149.642 s | 34.833 s | measured |
| The proof | 294.785 s | 48.987 s | measured |
| The request: the witness and the proof | 444.427 s | 83.821 s | measured |
| SP1's compressed proof of the guest's run (M19's guest there, M24's here) | 41.334 s | 27.793 s | measured |
| The request with SP1's part | 485.761 s | 111.614 s | derived |
| The control between the two machines: SP1's smallest compressed proof | 1.653 s | 1.557 s, 0.942 times | measured; derived |
| The serving time of a reply of 512 tokens on this machine, at full load | not measured | 0.013407 GPU-seconds | derived from measured runs |
| **The request over the serving time measured on the same machine** | no such figure | **8,325 times** | derived |
| The request over the benchmark's serving time for an H200, 0.010218 GPU-seconds | 47,538 times | 10,923 times | derived; the serving time asserted |
| The proof | 6,295,904 bytes | the same bytes | measured |
| The card's peak memory | 32,883 MB of 150,121 MB | 33,417 MB of 150,121 MB | measured |

- **The H200's multiple, measured: 8,325 times serving.** The request took 111.614 s on this machine and a served
  reply 0.013407 GPU-seconds on the same machine: one request proved alone, on 512 + 512 tokens. It is within the
  goal of 10,000 times. No control is needed between the two halves: one machine, one card.
- **The serving time measured here is 1.312 times the benchmark's.** The benchmark gives 0.010218 GPU-seconds a reply
  on an H200 (asserted); this machine's untuned vLLM served a reply in 0.013407 GPU-seconds, at the faster of the two
  levels of concurrency (`max_num_seqs` 1024; three timed runs of 8,192 requests, the slowest 1.010 times the
  fastest; 0.014474 at the level 256). Over the asserted time the same 111.614 s are 10,923 times, over the goal.
  Which of the two a reader takes is theirs: the first is what this project measured, on one machine; the second
  takes a serving set-up this project did not reproduce.
- **The serving time is of this set-up, not of the best one can do.** While a model was loaded the card's
  utilisation was 32.9 % on average in the samples of `nvidia-smi`, and at 90 % or more in 1 sample of 753: GPT-2
  124M does not fill an H200 in this set-up (on M12's L40S the average was 67.7 %, `serving-time.md`). A set-up that
  served faster would give a larger multiple for the same proof.
- **The request's time is 0.230 of M21's** (derived; two machines, the control 0.942): 111.614 s where M21 took
  485.761 s. The witness and the proof are shorter as on the L40S (`M22-card.md`, `M23-card.md`: the lookups' inputs
  are read on the card), and SP1's step with the lighter guest (`M24-guest.md`).
- **The tensor proof is M20's and M21's, byte for byte** (SHA-256 `ee299cfa…6859`), and the L40S's of `M22-card.md`
  (`cmp` on the laptop). The card's check passed before any time was taken. SP1's compressed proof of the whole
  request's verifier was made on the card and VERIFIED there and on the laptop; the guest's eight stages ran on the
  laptop with exit code 0, the public values the claim, C and the sizes.
- **The guest's prover gas** on this proof is the L40S's, the proof being the same: 150,963,988 PGU as SP1 reports
  it, in the form of one tree a lookup argument at a piece of 2^28 (`M24-guest.md` gives it with the input rows and
  beside D-024's line).
- **B's stop rule (D-025) is not met**: with the build of this record the H200 is at 8,325 times (10,923 over the
  asserted time) and the L40S at 4,045 times, both under B's line of 20,000.
- **The two machines differ in both directions.** The witness, which is the CPUs' work, took 34.833 s here and
  30.836 s on the L40S's machine of `M22-card.md`; the lookup arguments, which are the card's, 2.902 s here and
  5.709 s there. The two machines' CPUs differ (the transcripts name them), so the request's time on one does not
  stand beside the other's as a card's.
- **No security claim**, as above.

## What was not measured, and what is left open

- **One proof of the request**, and one serving run of three timed runs a level. No spread of the proof's time is
  known.
- **No profile on this machine**: where the H200's time goes inside each phase was not split (the split of
  `M22-card.md` is the L40S's).
- **A tuned serving set-up.** vLLM ran with its defaults but the level of concurrency, as in `serving-time.md`; the
  card was not saturated. The benchmark's serving time was not reproduced.
- **The serving run was not bound to 15 CPUs**: it ran with the machine's 16, as `scripts/serve-gpt2-gpu.sh` runs
  it and as on M12's third machine. The proof was bound to 15.
- **The tamper cases** are those of milestone M24's record, on M18's request at a piece of 2^22: they say nothing
  about changes that were not tried, and none was tried on this card's proof.
- **Gemma 3 270M** was not served or proved on this card.
- **No security claim**, as above.

## How to read it

- The lines under `## Card 1: NVIDIA H200` are those the card's run saved (`scripts/m20-gpu.sh`, its results'
  files), copied without change but for the machine's paths; those under `## The laptop` are the laptop's commands on
  the card's files. Under `## The serving run on the same machine` are the lines of `setup.log` that name the
  machine, the packages and the model's file (the output of the package managers between them is left out), then
  `run.log` whole; under `## The samples of the GPU during the serving run`, `gpu-samples.csv` whole.
  `model/m25_h200.py` reads all of them, with `model/m20_card.py` for the card's run and `model/serving.py` for the
  serving run, and refuses a record whose figures do not hold together (`tests/stage4/test_m25_h200.py`).
- The MACHINE line is the laptop's clock at the machine's creation and at its release.

## How it was run

- **The code.** Commit `9eac70c`, the bundle of `M22-card.md`: `out/m20/m20-bundle.tar`, 152,064,000 bytes, SHA-256
  `c40dc014d5d7238eae055d21e98ee0f21581b5fa7a4657d7aa3ce431a6984cb5`, compared on the machine before any step.
- **The machine.** A rented virtual machine with one H200, 16 CPUs of which the proof's run took 15, 196 GiB of
  memory and 200 GiB of disk, with Ubuntu 24.04, NVIDIA's driver 570 and CUDA 12.8. It was rented once the L40S of
  `M22-card.md` had passed its card's check with the same bundle. The run started with:

  ```
  cd ~ && tar xf m20-bundle.tar && cd m20-bundle
  export PATH=/usr/local/cuda/bin:$PATH
  bash m20-gpu.sh
  ```

  without step 7: the timing runs were the L40S's.
- **The serving run**, after the log's last line was `M20 GPU DONE` and the results were copied. No process of
  SP1's GPU server was left and the card's memory was free (0 MiB in use). `scripts/serve-gpt2-gpu.sh` and
  `scripts/serve-gpt2.py` were copied to the machine, unchanged since the record of M12 (SHA-256 `43e5f847…8cc8` and
  `54d5aa8c…f7ed`, compared there), and run as root in a folder of their own:

  ```
  cd /root/serve && bash serve-gpt2-gpu.sh
  ```

  It installs vLLM 0.11.0 from PyPI, downloads GPT-2 124M at the revision of `serving-time.md` without any token,
  and serves replies of 16, 64 and 512 tokens at the levels of concurrency 256 and 1024, three timed runs each,
  with a sample of `nvidia-smi` a second. pip reported, during the set-up, that a package of the machine's image
  wants a newer `huggingface-hub` than vLLM 0.11.0 takes; the run does not use that package. The laptop copied the
  logs and released the machine.
- **Why one machine for both halves, and why after the L40S.** A multiple of two machines needs a control between
  them; of one machine it needs none. The bundle went to the H200 only once the L40S had shown that its card's check
  passes, so that a second failure of the check could not cost an H200's time too.
- Nothing of the rental but its GPU-hours is in this record (D-014).

## The machines

One line a rented machine: the laptop's clock (UTC) when the command that created it was sent, and once the command
that released it had returned. `model/m22_card.py` derives the GPU-hours of items 16 to 19 from these lines and
those of `M22-card.md`: 0.634 here, 1.509 in all, of the cap of 4 that the maintainer set (derived; not a billed
figure).

```
MACHINE card="NVIDIA H200" created=2026-12-08T19:08:49Z released=2026-12-08T19:46:51Z run=card1
```

## Card 1: NVIDIA H200

The steps of the run as its log `m20-gpu.log` dates them (UTC):

```
== 2026-12-08T19:11:20Z the bundle
commit: 9eac70c54480f24c58f96245ea381538dfe4c369
== 2026-12-08T19:11:20Z the card
== 2026-12-08T19:12:02Z the CPUs and the memory
== 2026-12-08T19:12:02Z SP1's set-up and the control: SP1's smallest compressed proof, through the scripts of milestone M5
== 2026-12-08T19:16:20Z the build: the guest programs of the bundle, crates/tensor-host with the card's passes for sm_90
== 2026-12-08T19:19:01Z the card's check: its passes against the CPU prover, word for word
== 2026-12-08T19:24:43Z the full request at a piece of 2^28, the card's passes, 15 CPUs
== 2026-12-08T19:26:34Z SP1's compressed proof of the whole request's verifier, on the card
== 2026-12-08T19:27:15Z SP1's verifier on this machine's CPU
M20 GPU DONE (2026-12-08T19:27:18Z)
```

The machine's `card.txt`, `cpus.txt`, `nvcc.txt`, `build.txt` and `model-program.txt`:

```
name, compute_cap, memory.total [MiB], driver_version, clocks.max.sm [MHz], clocks.max.memory [MHz], power.limit [W], pcie.link.gen.max, pcie.link.width.max
NVIDIA H200, 9.0, 143771 MiB, 570.211.01, 1980 MHz, 3201 MHz, 700.00 W, 5, 16
CPUS n=15 list=0,1,2,3,4,5,6,7,8,9,10,11,12,13,14 allowed=16 model="Intel(R) Xeon(R) Platinum 8468" memory_kib=206122960
DISK free_kib=180006584
Cuda compilation tools, release 12.8, V12.8.93
Build cuda_12.8.r12.8/compiler.35583870_0
NVCC card.cu sm_90 built in 42 s
cargo 1.99.0 (5f94df478 2026-08-27)
rustc 1.99.0 (b940084d7 2026-09-28)
BUILD sm_90 build_s=157 tensor_sha256=68d719cdab826d83f05fcd255d3518cb6aadf81cf7d2ea337e3e4bf2830d7ea4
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
RESULT prove prover=cuda kind=compressed mode=checked prompt=4 reply=5 weights_bytes=5944 hints_bytes=8144 cycles=not-counted gas=not-counted client_s=1.087 setup_s=11.985 prove_s=1.557 sp1_verify_s=0.045 peak_rss_bytes=40833024 gpu_server_peak_rss_bytes=12471037952 proof_bytes=1272703 public_values_bytes=134 vkey=0x00367bc866312a25d0d138a577695815130880f4ba811b03f1c12ae7b6dada82 requests=1
VERIFIED
CONTAINER proof=smallest samples=2 mean_cpus=1.07 periods=0 throttled_periods=0 throttled_s=0.000
GPU RUN DONE: 1 proof(s) made and verified, 16 s
```

The card's check (`check.txt`), its passes against the CPU prover:

```
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test the_tables_passes_give_the_cpus_proof_on_gpt2_at_16_and_16 has been running for over 60 seconds
test the_tables_passes_give_the_cpus_proof_on_the_synthetic_models has been running for over 60 seconds
test the_tables_passes_give_the_cpus_proof_on_gpt2_at_16_and_16 ... ok
test the_tables_passes_give_the_cpus_proof_on_the_synthetic_models ... ok
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 240.39s
test every_kind_of_gpt2_and_of_the_synthetic_models_gives_the_rusts_terms ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
CHECK exit=0 wall_s=342
```

The full request (`full.txt`, `tensor card-prove` under `/usr/bin/time -v`):

```
RESULT card_witness T=1024 piece=28 part="the forward pass of crates/model" seconds=5.702
RESULT card_witness T=1024 piece=28 part="the cells and the products' outputs" seconds=24.212
RESULT card_witness T=1024 piece=28 part="the uses of the tables' rows" seconds=4.901
RESULT card_witness T=1024 piece=28 part="the table of exceptions" seconds=0.007
RESULT card_phase T=1024 piece=28 phase="commitment of the request" seconds=15.426
RESULT card_phase T=1024 piece=28 phase="the trees' leaves" seconds=0.382
RESULT card_phase T=1024 piece=28 phase="lookup arguments" seconds=2.902
RESULT card_phase T=1024 piece=28 phase="zero-checks" seconds=6.274
RESULT card_phase T=1024 piece=28 phase="products" seconds=5.339
RESULT card_phase T=1024 piece=28 phase="batching" seconds=2.982
RESULT card_phase T=1024 piece=28 phase="opening of the request" seconds=8.105
RESULT card_phase T=1024 piece=28 phase="opening of R" seconds=7.536
RESULT card_part T=1024 piece=28 part="lookup arguments: the sides' values" seconds=0.002
RESULT card_part T=1024 piece=28 part="zero-checks: the inputs laid out by the host" seconds=0.196
RESULT card_part T=1024 piece=28 part="zero-checks: the engine's pass" seconds=5.536
RESULT card_part T=1024 piece=28 part="zero-checks: the boxes' values" seconds=0.528
RESULT card_part T=1024 piece=28 part="zero-checks: the prover's own checks" seconds=0.001
RESULT card_host T=1024 piece=28 part="witness: cells to the card" seconds=3.361
RESULT card_host T=1024 piece=28 part="witness: inputs to the card" seconds=0.524
RESULT card_host T=1024 piece=28 part="witness: inputs laid out" seconds=0.169
RESULT card_host T=1024 piece=28 part="witness: counts merged" seconds=0.101
RESULT card_host T=1024 piece=28 part="trees" seconds=27.791
RESULT card_host T=1024 piece=28 part="inputs laid out" seconds=0.048
RESULT card_host T=1024 piece=28 part="inputs to the card" seconds=0.021
RESULT card_host T=1024 piece=28 part="the sides" seconds=0.001
RESULT card_host T=1024 piece=28 part="zero-checks: inputs laid out" seconds=0.196
RESULT card_host T=1024 piece=28 part="zero-checks: inputs to the card" seconds=0.389
RESULT card_host T=1024 piece=28 part="columns to the card" seconds=0.734
RESULT card_prove T=1024 P=512 R=512 piece=28 table=card lay=card profile=no recounted=0 card="NVIDIA H200" card_memory_MB=150121 card_peak_MB=33417 threads=15 arguments=27 cut_sumchecks=1 R_values_s=1.389 witness_s=34.833 commit_R_s=23.334 proof_s=48.987 request_s=83.821 verify_native_s=0.241 proof_bytes=6295904 proof_sha256=ee299cfa756d05676930ed50d2b7f7633b2202dfbf79a218b7b2dcdf2fa06859 peak_rss_MB=39824.9
RESULT card_claim T=1024 piece=28 accepted=yes reply_equal_request=yes reply_tokens=512 outputs_equal_crates_model=yes R=96361072cd714a5d92d06515d21a634db86b13127fc73b3372464f015e687777 C=733e0561f29a842bf3ff640f3ac9fa328f695535458d152549c9dc5db489ad2f claim_bytes=4162 claim_sha256=7e53218f0efec1385ae9044d00ba3e3f39a27cc73b62df4955520cfa8c8fdec4
	Elapsed (wall clock) time (h:mm:ss or m:ss): 1:50.38
	Maximum resident set size (kbytes): 38891520
```

SP1's compressed proof of the whole request's verifier on the card (`sp1-full-N.txt`), and SP1's verifier on the
machine's CPU (`sp1-verify.txt`):

```
(sp1-full-1.txt)
RESULT card_sp1_client backend=cuda client_s=0.886
RESULT card_sp1_prove backend=cuda kind=compressed setup_s=12.090 prove_s=27.793 proof_bytes=1276835 proof_sha256=e5f62f541eae86d9b4e914bf0600f14d332b8942e96f2cb1afccd1ebd58aec09 public_values_bytes=4266 public_values_equal_claim_C_sizes=yes
	Elapsed (wall clock) time (h:mm:ss or m:ss): 0:41.01
	Maximum resident set size (kbytes): 188836
RESULT card_sp1_verify kind=compressed sp1_version=v6.1.0 vkey=0x000e8c89f9b29ef46ddac2e85668dff44158bdef5d6c76e3931bf43aa107d8a6 proof_bytes=1276835 proof_sha256=e5f62f541eae86d9b4e914bf0600f14d332b8942e96f2cb1afccd1ebd58aec09 verify_s=0.045 verdict=VERIFIED public_values_equal_claim_C_sizes=yes
```

## The laptop

The laptop's commands on the card's files, at the commit of the bundle:

```
$ crates/tensor-host/target/release/tensor model-root out/gpt2-int.bin
RESULT model_root R=96361072cd714a5d92d06515d21a634db86b13127fc73b3372464f015e687777 sha256=9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a file_bytes=128057104 elements=134217728 log_n=27 columns=8 values_s=0.216 commit_s=15.140 peak_rss_MB=5173.7 sizes=12,768,12,6,3072,50257,1024,22528,14
$ crates/tensor-host/target/release/tensor card-sp1-verify out/gpt2-int.bin out/m25/run-h200/files/results/full.claim out/m25/run-h200/files/results/full.proof out/m25/run-h200/files/results/full.sp1
RESULT card_sp1_verify kind=compressed sp1_version=v6.1.0 vkey=0x000e8c89f9b29ef46ddac2e85668dff44158bdef5d6c76e3931bf43aa107d8a6 proof_bytes=1276835 proof_sha256=e5f62f541eae86d9b4e914bf0600f14d332b8942e96f2cb1afccd1ebd58aec09 verify_s=0.027 verdict=VERIFIED public_values_equal_claim_C_sizes=yes
$ crates/tensor-host/target/release/tensor model-guest out/gpt2-int.bin out/m25/run-h200/files/results/full.claim out/m25/run-h200/files/results/full.proof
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

## The serving run on the same machine

vLLM 0.11.0, the method of `research/runs/serving-time.md`, by `scripts/serve-gpt2-gpu.sh`, after the proofs, with
SP1's GPU server stopped. `model/serving.py` reads the lines `RESULT`.

```
start 2026-12-08T19:28:00Z
NVIDIA H200, 143771 MiB, 570.211.01
16
MemTotal:       206122960 kB
huggingface_hub                          0.36.2
tokenizers                               0.22.2
torch                                    2.8.0
transformers                             4.57.6
triton                                   3.4.0
vllm                                     0.11.0
248dfc3911869ec493c76e65bf2fcf7f615828b0254c12b473182f0f81d3a707  /root/.cache/huggingface/hub/models--openai-community--gpt2/snapshots/607a30d783dfa663caf39e06633721c8d4cfcd7e/model.safetensors
setup done 2026-12-08T19:32:42Z
start 2026-12-08T19:32:42Z
248dfc3911869ec493c76e65bf2fcf7f615828b0254c12b473182f0f81d3a707  /root/.cache/huggingface/hub/models--openai-community--gpt2/snapshots/607a30d783dfa663caf39e06633721c8d4cfcd7e/model.safetensors
=== max_num_seqs 256, 19:32:42Z
VERSIONS python=3.12.3 vllm=0.11.0 torch=2.8.0+cu128 cuda=12.8
RESULT full-load n=16 max_num_seqs=256 run=1 requests=65536 reply_tokens=1048576 wall_s=27.746 reply_tokens_per_s=37791.6 gpu_s_per_reply=4.2337e-04
RESULT full-load n=16 max_num_seqs=256 run=2 requests=65536 reply_tokens=1048576 wall_s=27.821 reply_tokens_per_s=37689.5 gpu_s_per_reply=4.2452e-04
RESULT full-load n=16 max_num_seqs=256 run=3 requests=65536 reply_tokens=1048576 wall_s=27.976 reply_tokens_per_s=37481.6 gpu_s_per_reply=4.2688e-04
SUMMARY full-load n=16 max_num_seqs=256 runs=3 requests=65536 mean_wall_s=27.848 min_wall_s=27.746 max_wall_s=27.976 mean_gpu_s_per_reply=4.2492e-04
SUMMARY single n=16 runs=5 mean_wall_s=0.0205 min_wall_s=0.0198 max_wall_s=0.0217
RESULT full-load n=64 max_num_seqs=256 run=1 requests=16384 reply_tokens=1048576 wall_s=23.775 reply_tokens_per_s=44104.6 gpu_s_per_reply=1.4511e-03
RESULT full-load n=64 max_num_seqs=256 run=2 requests=16384 reply_tokens=1048576 wall_s=23.406 reply_tokens_per_s=44799.1 gpu_s_per_reply=1.4286e-03
RESULT full-load n=64 max_num_seqs=256 run=3 requests=16384 reply_tokens=1048576 wall_s=23.284 reply_tokens_per_s=45034.5 gpu_s_per_reply=1.4211e-03
SUMMARY full-load n=64 max_num_seqs=256 runs=3 requests=16384 mean_wall_s=23.488 min_wall_s=23.284 max_wall_s=23.775 mean_gpu_s_per_reply=1.4336e-03
SUMMARY single n=64 runs=5 mean_wall_s=0.0762 min_wall_s=0.0758 max_wall_s=0.0770
RESULT full-load n=512 max_num_seqs=256 run=1 requests=2048 reply_tokens=1048576 wall_s=29.593 reply_tokens_per_s=35433.8 gpu_s_per_reply=1.4449e-02
RESULT full-load n=512 max_num_seqs=256 run=2 requests=2048 reply_tokens=1048576 wall_s=29.674 reply_tokens_per_s=35336.9 gpu_s_per_reply=1.4489e-02
RESULT full-load n=512 max_num_seqs=256 run=3 requests=2048 reply_tokens=1048576 wall_s=29.659 reply_tokens_per_s=35354.0 gpu_s_per_reply=1.4482e-02
SUMMARY full-load n=512 max_num_seqs=256 runs=3 requests=2048 mean_wall_s=29.642 min_wall_s=29.593 max_wall_s=29.674 mean_gpu_s_per_reply=1.4474e-02
SUMMARY single n=512 runs=5 mean_wall_s=0.6190 min_wall_s=0.6126 max_wall_s=0.6292
SERVE DONE
=== max_num_seqs 1024, 19:37:26Z
VERSIONS python=3.12.3 vllm=0.11.0 torch=2.8.0+cu128 cuda=12.8
RESULT full-load n=16 max_num_seqs=1024 run=1 requests=65536 reply_tokens=1048576 wall_s=23.098 reply_tokens_per_s=45396.0 gpu_s_per_reply=3.5245e-04
RESULT full-load n=16 max_num_seqs=1024 run=2 requests=65536 reply_tokens=1048576 wall_s=23.515 reply_tokens_per_s=44591.3 gpu_s_per_reply=3.5881e-04
RESULT full-load n=16 max_num_seqs=1024 run=3 requests=65536 reply_tokens=1048576 wall_s=24.082 reply_tokens_per_s=43542.3 gpu_s_per_reply=3.6746e-04
SUMMARY full-load n=16 max_num_seqs=1024 runs=3 requests=65536 mean_wall_s=23.565 min_wall_s=23.098 max_wall_s=24.082 mean_gpu_s_per_reply=3.5958e-04
SUMMARY single n=16 runs=5 mean_wall_s=0.0207 min_wall_s=0.0202 max_wall_s=0.0220
RESULT full-load n=64 max_num_seqs=1024 run=1 requests=16384 reply_tokens=1048576 wall_s=20.458 reply_tokens_per_s=51254.0 gpu_s_per_reply=1.2487e-03
RESULT full-load n=64 max_num_seqs=1024 run=2 requests=16384 reply_tokens=1048576 wall_s=20.419 reply_tokens_per_s=51352.5 gpu_s_per_reply=1.2463e-03
RESULT full-load n=64 max_num_seqs=1024 run=3 requests=16384 reply_tokens=1048576 wall_s=20.286 reply_tokens_per_s=51689.5 gpu_s_per_reply=1.2382e-03
SUMMARY full-load n=64 max_num_seqs=1024 runs=3 requests=16384 mean_wall_s=20.388 min_wall_s=20.286 max_wall_s=20.458 mean_gpu_s_per_reply=1.2444e-03
SUMMARY single n=64 runs=5 mean_wall_s=0.0771 min_wall_s=0.0756 max_wall_s=0.0823
RESULT full-load n=512 max_num_seqs=1024 run=1 requests=8192 reply_tokens=4194304 wall_s=109.067 reply_tokens_per_s=38456.4 gpu_s_per_reply=1.3314e-02
RESULT full-load n=512 max_num_seqs=1024 run=2 requests=8192 reply_tokens=4194304 wall_s=110.201 reply_tokens_per_s=38060.5 gpu_s_per_reply=1.3452e-02
RESULT full-load n=512 max_num_seqs=1024 run=3 requests=8192 reply_tokens=4194304 wall_s=110.212 reply_tokens_per_s=38056.7 gpu_s_per_reply=1.3454e-02
SUMMARY full-load n=512 max_num_seqs=1024 runs=3 requests=8192 mean_wall_s=109.827 min_wall_s=109.067 max_wall_s=110.212 mean_gpu_s_per_reply=1.3407e-02
SUMMARY single n=512 runs=5 mean_wall_s=0.6205 min_wall_s=0.6142 max_wall_s=0.6235
SERVE DONE
ALL DONE 2026-12-08T19:45:43Z
```

## The samples of the GPU during the serving run

`gpu-samples.csv`: the time, the card's utilisation and its memory in use, about every second.

```
2026/12/08 19:32:43.216, 0 %, 0 MiB
2026/12/08 19:32:44.217, 0 %, 0 MiB
2026/12/08 19:32:45.217, 0 %, 0 MiB
2026/12/08 19:32:46.217, 0 %, 0 MiB
2026/12/08 19:32:47.553, 0 %, 0 MiB
2026/12/08 19:32:48.554, 0 %, 0 MiB
2026/12/08 19:32:49.554, 0 %, 0 MiB
2026/12/08 19:32:50.554, 0 %, 0 MiB
2026/12/08 19:32:51.554, 0 %, 0 MiB
2026/12/08 19:32:52.555, 0 %, 0 MiB
2026/12/08 19:32:53.555, 0 %, 0 MiB
2026/12/08 19:32:54.555, 0 %, 0 MiB
2026/12/08 19:32:55.555, 0 %, 0 MiB
2026/12/08 19:32:56.555, 0 %, 0 MiB
2026/12/08 19:32:57.556, 0 %, 0 MiB
2026/12/08 19:32:58.556, 0 %, 0 MiB
2026/12/08 19:32:59.556, 0 %, 0 MiB
2026/12/08 19:33:00.556, 0 %, 4 MiB
2026/12/08 19:33:01.556, 2 %, 1041 MiB
2026/12/08 19:33:02.556, 0 %, 967 MiB
2026/12/08 19:33:03.556, 0 %, 967 MiB
2026/12/08 19:33:04.557, 0 %, 967 MiB
2026/12/08 19:33:05.557, 0 %, 967 MiB
2026/12/08 19:33:06.557, 0 %, 967 MiB
2026/12/08 19:33:07.557, 0 %, 967 MiB
2026/12/08 19:33:08.558, 95 %, 1401 MiB
2026/12/08 19:33:09.558, 0 %, 1751 MiB
2026/12/08 19:33:10.558, 4 %, 129159 MiB
2026/12/08 19:33:11.558, 3 %, 129257 MiB
2026/12/08 19:33:12.558, 0 %, 129833 MiB
2026/12/08 19:33:13.558, 0 %, 129833 MiB
2026/12/08 19:33:14.558, 27 %, 129833 MiB
2026/12/08 19:33:15.559, 15 %, 129833 MiB
2026/12/08 19:33:16.559, 15 %, 129833 MiB
2026/12/08 19:33:17.559, 14 %, 129833 MiB
2026/12/08 19:33:18.559, 9 %, 129833 MiB
2026/12/08 19:33:19.559, 7 %, 129833 MiB
2026/12/08 19:33:20.560, 26 %, 129833 MiB
2026/12/08 19:33:21.560, 27 %, 129833 MiB
2026/12/08 19:33:22.560, 27 %, 129833 MiB
2026/12/08 19:33:23.560, 27 %, 129833 MiB
2026/12/08 19:33:24.560, 27 %, 129833 MiB
2026/12/08 19:33:25.560, 26 %, 129833 MiB
2026/12/08 19:33:26.561, 26 %, 129833 MiB
2026/12/08 19:33:27.561, 26 %, 129833 MiB
2026/12/08 19:33:28.561, 28 %, 129833 MiB
2026/12/08 19:33:29.561, 27 %, 129833 MiB
2026/12/08 19:33:30.561, 27 %, 129833 MiB
2026/12/08 19:33:31.561, 16 %, 129833 MiB
2026/12/08 19:33:32.562, 26 %, 129833 MiB
2026/12/08 19:33:33.562, 26 %, 129833 MiB
2026/12/08 19:33:34.562, 26 %, 129833 MiB
2026/12/08 19:33:35.562, 26 %, 129833 MiB
2026/12/08 19:33:36.562, 27 %, 129833 MiB
2026/12/08 19:33:37.562, 26 %, 129833 MiB
2026/12/08 19:33:38.562, 27 %, 129833 MiB
2026/12/08 19:33:39.563, 28 %, 129833 MiB
2026/12/08 19:33:40.563, 28 %, 129833 MiB
2026/12/08 19:33:41.563, 27 %, 129833 MiB
2026/12/08 19:33:42.563, 15 %, 129833 MiB
2026/12/08 19:33:43.563, 8 %, 129833 MiB
2026/12/08 19:33:44.564, 26 %, 129833 MiB
2026/12/08 19:33:45.564, 15 %, 129833 MiB
2026/12/08 19:33:46.564, 8 %, 129833 MiB
2026/12/08 19:33:47.564, 26 %, 129833 MiB
2026/12/08 19:33:48.564, 26 %, 129833 MiB
2026/12/08 19:33:49.564, 27 %, 129833 MiB
2026/12/08 19:33:50.565, 26 %, 129833 MiB
2026/12/08 19:33:51.565, 26 %, 129833 MiB
2026/12/08 19:33:52.565, 26 %, 129833 MiB
2026/12/08 19:33:53.565, 26 %, 129833 MiB
2026/12/08 19:33:54.565, 27 %, 129833 MiB
2026/12/08 19:33:55.565, 26 %, 129833 MiB
2026/12/08 19:33:56.566, 27 %, 129833 MiB
2026/12/08 19:33:57.566, 27 %, 129833 MiB
2026/12/08 19:33:58.566, 26 %, 129833 MiB
2026/12/08 19:33:59.566, 26 %, 129833 MiB
2026/12/08 19:34:00.566, 27 %, 129833 MiB
2026/12/08 19:34:01.567, 28 %, 129833 MiB
2026/12/08 19:34:02.567, 27 %, 129833 MiB
2026/12/08 19:34:03.567, 26 %, 129833 MiB
2026/12/08 19:34:04.567, 27 %, 129833 MiB
2026/12/08 19:34:05.567, 26 %, 129833 MiB
2026/12/08 19:34:06.567, 28 %, 129833 MiB
2026/12/08 19:34:07.568, 26 %, 129833 MiB
2026/12/08 19:34:08.568, 28 %, 129833 MiB
2026/12/08 19:34:09.568, 17 %, 129833 MiB
2026/12/08 19:34:10.568, 11 %, 129833 MiB
2026/12/08 19:34:11.568, 15 %, 129833 MiB
2026/12/08 19:34:12.569, 10 %, 129833 MiB
2026/12/08 19:34:13.569, 8 %, 129833 MiB
2026/12/08 19:34:14.569, 10 %, 129833 MiB
2026/12/08 19:34:15.569, 26 %, 129833 MiB
2026/12/08 19:34:16.569, 27 %, 129833 MiB
2026/12/08 19:34:17.570, 26 %, 129833 MiB
2026/12/08 19:34:18.570, 28 %, 129833 MiB
2026/12/08 19:34:19.570, 26 %, 129833 MiB
2026/12/08 19:34:20.570, 28 %, 129833 MiB
2026/12/08 19:34:21.570, 27 %, 129833 MiB
2026/12/08 19:34:22.570, 26 %, 129833 MiB
2026/12/08 19:34:23.571, 27 %, 129833 MiB
2026/12/08 19:34:24.571, 27 %, 129833 MiB
2026/12/08 19:34:25.571, 27 %, 129833 MiB
2026/12/08 19:34:26.571, 28 %, 129833 MiB
2026/12/08 19:34:27.571, 27 %, 129833 MiB
2026/12/08 19:34:28.571, 28 %, 129833 MiB
2026/12/08 19:34:29.571, 28 %, 129833 MiB
2026/12/08 19:34:30.572, 27 %, 129833 MiB
2026/12/08 19:34:31.572, 28 %, 129833 MiB
2026/12/08 19:34:32.572, 28 %, 129833 MiB
2026/12/08 19:34:33.572, 26 %, 129833 MiB
2026/12/08 19:34:34.572, 27 %, 129833 MiB
2026/12/08 19:34:35.572, 27 %, 129833 MiB
2026/12/08 19:34:36.573, 26 %, 129833 MiB
2026/12/08 19:34:37.573, 0 %, 129833 MiB
2026/12/08 19:34:38.573, 13 %, 129833 MiB
2026/12/08 19:34:39.573, 19 %, 129833 MiB
2026/12/08 19:34:40.573, 29 %, 129833 MiB
2026/12/08 19:34:41.573, 28 %, 129833 MiB
2026/12/08 19:34:42.574, 31 %, 129833 MiB
2026/12/08 19:34:43.574, 30 %, 129833 MiB
2026/12/08 19:34:44.574, 32 %, 129833 MiB
2026/12/08 19:34:45.574, 31 %, 129833 MiB
2026/12/08 19:34:46.575, 30 %, 129833 MiB
2026/12/08 19:34:47.575, 31 %, 129833 MiB
2026/12/08 19:34:48.575, 21 %, 129833 MiB
2026/12/08 19:34:49.575, 30 %, 129833 MiB
2026/12/08 19:34:50.575, 22 %, 129833 MiB
2026/12/08 19:34:51.576, 31 %, 129833 MiB
2026/12/08 19:34:52.576, 31 %, 129833 MiB
2026/12/08 19:34:53.576, 32 %, 129833 MiB
2026/12/08 19:34:54.576, 30 %, 129833 MiB
2026/12/08 19:34:55.576, 31 %, 129833 MiB
2026/12/08 19:34:56.576, 30 %, 129833 MiB
2026/12/08 19:34:57.577, 30 %, 129833 MiB
2026/12/08 19:34:58.577, 31 %, 129833 MiB
2026/12/08 19:34:59.577, 30 %, 129833 MiB
2026/12/08 19:35:00.577, 31 %, 129833 MiB
2026/12/08 19:35:01.577, 31 %, 129833 MiB
2026/12/08 19:35:02.577, 17 %, 129833 MiB
2026/12/08 19:35:03.578, 30 %, 129833 MiB
2026/12/08 19:35:04.578, 30 %, 129833 MiB
2026/12/08 19:35:05.578, 30 %, 129833 MiB
2026/12/08 19:35:06.578, 31 %, 129833 MiB
2026/12/08 19:35:07.578, 31 %, 129833 MiB
2026/12/08 19:35:08.578, 31 %, 129833 MiB
2026/12/08 19:35:09.579, 30 %, 129833 MiB
2026/12/08 19:35:10.579, 31 %, 129833 MiB
2026/12/08 19:35:11.579, 32 %, 129833 MiB
2026/12/08 19:35:12.579, 32 %, 129833 MiB
2026/12/08 19:35:13.579, 30 %, 129833 MiB
2026/12/08 19:35:14.579, 31 %, 129833 MiB
2026/12/08 19:35:15.580, 31 %, 129833 MiB
2026/12/08 19:35:16.580, 31 %, 129833 MiB
2026/12/08 19:35:17.580, 32 %, 129833 MiB
2026/12/08 19:35:18.580, 30 %, 129833 MiB
2026/12/08 19:35:19.580, 30 %, 129833 MiB
2026/12/08 19:35:20.581, 32 %, 129833 MiB
2026/12/08 19:35:21.581, 30 %, 129833 MiB
2026/12/08 19:35:22.581, 34 %, 129833 MiB
2026/12/08 19:35:23.581, 32 %, 129833 MiB
2026/12/08 19:35:24.581, 29 %, 129833 MiB
2026/12/08 19:35:25.581, 19 %, 129833 MiB
2026/12/08 19:35:26.582, 14 %, 129833 MiB
2026/12/08 19:35:27.582, 30 %, 129833 MiB
2026/12/08 19:35:28.582, 32 %, 129833 MiB
2026/12/08 19:35:29.582, 30 %, 129833 MiB
2026/12/08 19:35:30.582, 30 %, 129833 MiB
2026/12/08 19:35:31.582, 32 %, 129833 MiB
2026/12/08 19:35:32.583, 32 %, 129833 MiB
2026/12/08 19:35:33.583, 31 %, 129833 MiB
2026/12/08 19:35:34.583, 32 %, 129833 MiB
2026/12/08 19:35:35.583, 31 %, 129833 MiB
2026/12/08 19:35:36.583, 34 %, 129833 MiB
2026/12/08 19:35:37.583, 32 %, 129833 MiB
2026/12/08 19:35:38.583, 29 %, 129833 MiB
2026/12/08 19:35:39.584, 31 %, 129833 MiB
2026/12/08 19:35:40.584, 30 %, 129833 MiB
2026/12/08 19:35:41.584, 25 %, 129833 MiB
2026/12/08 19:35:42.584, 27 %, 129833 MiB
2026/12/08 19:35:43.584, 27 %, 129833 MiB
2026/12/08 19:35:44.584, 31 %, 129833 MiB
2026/12/08 19:35:45.584, 29 %, 129833 MiB
2026/12/08 19:35:46.585, 29 %, 129833 MiB
2026/12/08 19:35:47.585, 30 %, 129833 MiB
2026/12/08 19:35:48.585, 37 %, 129833 MiB
2026/12/08 19:35:49.585, 39 %, 129841 MiB
2026/12/08 19:35:50.585, 42 %, 129841 MiB
2026/12/08 19:35:51.585, 46 %, 129841 MiB
2026/12/08 19:35:52.586, 50 %, 129841 MiB
2026/12/08 19:35:53.586, 42 %, 129841 MiB
2026/12/08 19:35:54.586, 42 %, 129841 MiB
2026/12/08 19:35:55.586, 46 %, 129841 MiB
2026/12/08 19:35:56.586, 46 %, 129841 MiB
2026/12/08 19:35:57.586, 43 %, 129841 MiB
2026/12/08 19:35:58.586, 44 %, 129841 MiB
2026/12/08 19:35:59.587, 46 %, 129841 MiB
2026/12/08 19:36:00.587, 41 %, 129841 MiB
2026/12/08 19:36:01.587, 43 %, 129841 MiB
2026/12/08 19:36:02.587, 38 %, 129841 MiB
2026/12/08 19:36:03.587, 40 %, 129841 MiB
2026/12/08 19:36:04.587, 35 %, 129841 MiB
2026/12/08 19:36:05.587, 43 %, 129841 MiB
2026/12/08 19:36:06.588, 46 %, 129841 MiB
2026/12/08 19:36:07.588, 47 %, 129841 MiB
2026/12/08 19:36:08.588, 43 %, 129841 MiB
2026/12/08 19:36:09.588, 44 %, 129841 MiB
2026/12/08 19:36:10.588, 46 %, 129841 MiB
2026/12/08 19:36:11.588, 59 %, 129841 MiB
2026/12/08 19:36:12.589, 42 %, 129841 MiB
2026/12/08 19:36:13.589, 46 %, 129841 MiB
2026/12/08 19:36:14.589, 47 %, 129841 MiB
2026/12/08 19:36:15.589, 40 %, 129841 MiB
2026/12/08 19:36:16.589, 42 %, 129841 MiB
2026/12/08 19:36:17.589, 47 %, 129841 MiB
2026/12/08 19:36:18.590, 48 %, 129841 MiB
2026/12/08 19:36:19.590, 42 %, 129841 MiB
2026/12/08 19:36:20.590, 44 %, 129841 MiB
2026/12/08 19:36:21.590, 46 %, 129841 MiB
2026/12/08 19:36:22.590, 18 %, 129841 MiB
2026/12/08 19:36:23.591, 42 %, 129841 MiB
2026/12/08 19:36:24.591, 46 %, 129841 MiB
2026/12/08 19:36:25.591, 46 %, 129841 MiB
2026/12/08 19:36:26.591, 38 %, 129841 MiB
2026/12/08 19:36:27.591, 42 %, 129841 MiB
2026/12/08 19:36:28.591, 46 %, 129841 MiB
2026/12/08 19:36:29.592, 46 %, 129841 MiB
2026/12/08 19:36:30.592, 39 %, 129841 MiB
2026/12/08 19:36:31.592, 42 %, 129841 MiB
2026/12/08 19:36:32.592, 45 %, 129841 MiB
2026/12/08 19:36:33.592, 50 %, 129841 MiB
2026/12/08 19:36:34.592, 42 %, 129841 MiB
2026/12/08 19:36:35.592, 44 %, 129841 MiB
2026/12/08 19:36:36.592, 45 %, 129841 MiB
2026/12/08 19:36:37.593, 61 %, 129841 MiB
2026/12/08 19:36:38.593, 43 %, 129841 MiB
2026/12/08 19:36:39.593, 47 %, 129841 MiB
2026/12/08 19:36:40.593, 47 %, 129841 MiB
2026/12/08 19:36:41.593, 40 %, 129841 MiB
2026/12/08 19:36:42.593, 43 %, 129841 MiB
2026/12/08 19:36:43.593, 41 %, 129841 MiB
2026/12/08 19:36:44.593, 43 %, 129841 MiB
2026/12/08 19:36:45.594, 40 %, 129841 MiB
2026/12/08 19:36:46.594, 43 %, 129841 MiB
2026/12/08 19:36:47.594, 46 %, 129841 MiB
2026/12/08 19:36:48.594, 63 %, 129841 MiB
2026/12/08 19:36:49.594, 42 %, 129841 MiB
2026/12/08 19:36:50.594, 45 %, 129841 MiB
2026/12/08 19:36:51.594, 46 %, 129841 MiB
2026/12/08 19:36:52.594, 39 %, 129841 MiB
2026/12/08 19:36:53.595, 43 %, 129841 MiB
2026/12/08 19:36:54.595, 45 %, 129841 MiB
2026/12/08 19:36:55.595, 47 %, 129841 MiB
2026/12/08 19:36:56.595, 42 %, 129841 MiB
2026/12/08 19:36:57.596, 37 %, 129841 MiB
2026/12/08 19:36:58.596, 35 %, 129841 MiB
2026/12/08 19:36:59.596, 36 %, 129841 MiB
2026/12/08 19:37:00.596, 35 %, 129841 MiB
2026/12/08 19:37:01.596, 45 %, 129841 MiB
2026/12/08 19:37:02.596, 46 %, 129841 MiB
2026/12/08 19:37:03.596, 37 %, 129841 MiB
2026/12/08 19:37:04.597, 42 %, 129841 MiB
2026/12/08 19:37:05.597, 45 %, 129841 MiB
2026/12/08 19:37:06.597, 48 %, 129841 MiB
2026/12/08 19:37:07.597, 40 %, 129841 MiB
2026/12/08 19:37:08.597, 43 %, 129841 MiB
2026/12/08 19:37:09.598, 45 %, 129841 MiB
2026/12/08 19:37:10.598, 47 %, 129841 MiB
2026/12/08 19:37:11.598, 42 %, 129841 MiB
2026/12/08 19:37:12.598, 45 %, 129841 MiB
2026/12/08 19:37:13.598, 46 %, 129841 MiB
2026/12/08 19:37:14.598, 46 %, 129841 MiB
2026/12/08 19:37:15.599, 43 %, 129841 MiB
2026/12/08 19:37:16.599, 45 %, 129841 MiB
2026/12/08 19:37:17.599, 46 %, 129841 MiB
2026/12/08 19:37:18.599, 41 %, 129841 MiB
2026/12/08 19:37:19.599, 42 %, 129841 MiB
2026/12/08 19:37:20.600, 44 %, 129841 MiB
2026/12/08 19:37:21.600, 50 %, 129841 MiB
2026/12/08 19:37:22.600, 47 %, 129841 MiB
2026/12/08 19:37:23.600, 48 %, 129841 MiB
2026/12/08 19:37:24.600, 49 %, 129841 MiB
2026/12/08 19:37:25.600, 100 %, 0 MiB
2026/12/08 19:37:26.601, 0 %, 0 MiB
2026/12/08 19:37:27.601, 0 %, 0 MiB
2026/12/08 19:37:28.601, 0 %, 0 MiB
2026/12/08 19:37:29.601, 0 %, 0 MiB
2026/12/08 19:37:30.601, 0 %, 0 MiB
2026/12/08 19:37:31.602, 0 %, 0 MiB
2026/12/08 19:37:32.602, 0 %, 0 MiB
2026/12/08 19:37:33.602, 0 %, 0 MiB
2026/12/08 19:37:34.602, 3 %, 619 MiB
2026/12/08 19:37:35.603, 0 %, 967 MiB
2026/12/08 19:37:36.603, 0 %, 967 MiB
2026/12/08 19:37:37.603, 0 %, 1185 MiB
2026/12/08 19:37:38.603, 4 %, 127737 MiB
2026/12/08 19:37:39.603, 3 %, 127853 MiB
2026/12/08 19:37:40.603, 0 %, 129933 MiB
2026/12/08 19:37:41.604, 0 %, 129933 MiB
2026/12/08 19:37:42.604, 17 %, 129933 MiB
2026/12/08 19:37:43.604, 13 %, 129933 MiB
2026/12/08 19:37:44.604, 13 %, 129933 MiB
2026/12/08 19:37:45.604, 13 %, 129933 MiB
2026/12/08 19:37:46.605, 17 %, 129933 MiB
2026/12/08 19:37:47.605, 26 %, 129933 MiB
2026/12/08 19:37:48.605, 26 %, 129933 MiB
2026/12/08 19:37:49.605, 26 %, 129933 MiB
2026/12/08 19:37:50.605, 18 %, 129933 MiB
2026/12/08 19:37:51.606, 24 %, 129933 MiB
2026/12/08 19:37:52.606, 26 %, 129933 MiB
2026/12/08 19:37:53.606, 21 %, 129933 MiB
2026/12/08 19:37:54.606, 16 %, 129933 MiB
2026/12/08 19:37:55.606, 26 %, 129933 MiB
2026/12/08 19:37:56.607, 24 %, 129933 MiB
2026/12/08 19:37:57.607, 28 %, 129933 MiB
2026/12/08 19:37:58.607, 9 %, 129933 MiB
2026/12/08 19:37:59.607, 13 %, 129933 MiB
2026/12/08 19:38:00.608, 26 %, 129933 MiB
2026/12/08 19:38:01.608, 26 %, 129933 MiB
2026/12/08 19:38:02.608, 24 %, 129933 MiB
2026/12/08 19:38:03.608, 23 %, 129933 MiB
2026/12/08 19:38:04.608, 22 %, 129933 MiB
2026/12/08 19:38:05.609, 12 %, 129939 MiB
2026/12/08 19:38:06.609, 14 %, 129939 MiB
2026/12/08 19:38:07.609, 13 %, 129939 MiB
2026/12/08 19:38:08.609, 11 %, 129939 MiB
2026/12/08 19:38:09.609, 4 %, 129939 MiB
2026/12/08 19:38:10.610, 3 %, 129939 MiB
2026/12/08 19:38:11.610, 23 %, 129939 MiB
2026/12/08 19:38:12.610, 26 %, 129939 MiB
2026/12/08 19:38:13.610, 17 %, 129939 MiB
2026/12/08 19:38:14.611, 26 %, 129939 MiB
2026/12/08 19:38:15.611, 23 %, 129939 MiB
2026/12/08 19:38:16.611, 22 %, 129939 MiB
2026/12/08 19:38:17.611, 4 %, 129939 MiB
2026/12/08 19:38:18.611, 20 %, 129939 MiB
2026/12/08 19:38:19.611, 24 %, 129939 MiB
2026/12/08 19:38:20.612, 12 %, 129939 MiB
2026/12/08 19:38:21.612, 24 %, 129939 MiB
2026/12/08 19:38:22.612, 24 %, 129939 MiB
2026/12/08 19:38:23.612, 25 %, 129939 MiB
2026/12/08 19:38:24.612, 14 %, 129939 MiB
2026/12/08 19:38:25.612, 25 %, 129939 MiB
2026/12/08 19:38:26.613, 26 %, 129939 MiB
2026/12/08 19:38:27.613, 24 %, 129939 MiB
2026/12/08 19:38:28.613, 24 %, 129939 MiB
2026/12/08 19:38:29.613, 11 %, 129941 MiB
2026/12/08 19:38:30.613, 10 %, 129941 MiB
2026/12/08 19:38:31.613, 8 %, 129941 MiB
2026/12/08 19:38:32.614, 5 %, 129941 MiB
2026/12/08 19:38:33.614, 9 %, 129941 MiB
2026/12/08 19:38:34.614, 23 %, 129941 MiB
2026/12/08 19:38:35.614, 24 %, 129941 MiB
2026/12/08 19:38:36.614, 24 %, 129941 MiB
2026/12/08 19:38:37.614, 23 %, 129941 MiB
2026/12/08 19:38:38.615, 9 %, 129941 MiB
2026/12/08 19:38:39.615, 24 %, 129941 MiB
2026/12/08 19:38:40.615, 6 %, 129941 MiB
2026/12/08 19:38:41.615, 21 %, 129941 MiB
2026/12/08 19:38:42.615, 24 %, 129941 MiB
2026/12/08 19:38:43.616, 23 %, 129941 MiB
2026/12/08 19:38:44.616, 24 %, 129941 MiB
2026/12/08 19:38:45.616, 27 %, 129941 MiB
2026/12/08 19:38:46.616, 26 %, 129941 MiB
2026/12/08 19:38:47.616, 27 %, 129941 MiB
2026/12/08 19:38:48.616, 26 %, 129941 MiB
2026/12/08 19:38:49.617, 25 %, 129941 MiB
2026/12/08 19:38:50.617, 21 %, 129941 MiB
2026/12/08 19:38:51.617, 21 %, 129941 MiB
2026/12/08 19:38:52.617, 23 %, 129941 MiB
2026/12/08 19:38:53.617, 25 %, 129941 MiB
2026/12/08 19:38:54.617, 13 %, 129941 MiB
2026/12/08 19:38:55.617, 13 %, 129941 MiB
2026/12/08 19:38:56.618, 34 %, 129941 MiB
2026/12/08 19:38:57.618, 18 %, 129941 MiB
2026/12/08 19:38:58.618, 25 %, 129941 MiB
2026/12/08 19:38:59.618, 26 %, 129941 MiB
2026/12/08 19:39:00.618, 17 %, 129941 MiB
2026/12/08 19:39:01.619, 27 %, 129941 MiB
2026/12/08 19:39:02.619, 16 %, 129941 MiB
2026/12/08 19:39:03.619, 26 %, 129941 MiB
2026/12/08 19:39:04.619, 26 %, 129941 MiB
2026/12/08 19:39:05.619, 26 %, 129941 MiB
2026/12/08 19:39:06.620, 30 %, 129941 MiB
2026/12/08 19:39:07.620, 23 %, 129941 MiB
2026/12/08 19:39:08.620, 26 %, 129941 MiB
2026/12/08 19:39:09.620, 23 %, 129941 MiB
2026/12/08 19:39:10.620, 26 %, 129941 MiB
2026/12/08 19:39:11.621, 31 %, 129941 MiB
2026/12/08 19:39:12.621, 22 %, 129941 MiB
2026/12/08 19:39:13.621, 25 %, 129941 MiB
2026/12/08 19:39:14.621, 26 %, 129941 MiB
2026/12/08 19:39:15.622, 9 %, 129941 MiB
2026/12/08 19:39:16.622, 26 %, 129941 MiB
2026/12/08 19:39:17.622, 26 %, 129941 MiB
2026/12/08 19:39:18.622, 26 %, 129941 MiB
2026/12/08 19:39:19.622, 12 %, 129941 MiB
2026/12/08 19:39:20.622, 26 %, 129941 MiB
2026/12/08 19:39:21.623, 17 %, 129941 MiB
2026/12/08 19:39:22.623, 26 %, 129941 MiB
2026/12/08 19:39:23.623, 26 %, 129941 MiB
2026/12/08 19:39:24.623, 32 %, 129941 MiB
2026/12/08 19:39:25.623, 24 %, 129941 MiB
2026/12/08 19:39:26.623, 26 %, 129941 MiB
2026/12/08 19:39:27.624, 23 %, 129941 MiB
2026/12/08 19:39:28.624, 23 %, 129941 MiB
2026/12/08 19:39:29.624, 28 %, 129941 MiB
2026/12/08 19:39:30.624, 24 %, 129941 MiB
2026/12/08 19:39:31.624, 24 %, 129941 MiB
2026/12/08 19:39:32.624, 22 %, 129941 MiB
2026/12/08 19:39:33.625, 21 %, 129941 MiB
2026/12/08 19:39:34.625, 26 %, 129941 MiB
2026/12/08 19:39:35.625, 17 %, 129941 MiB
2026/12/08 19:39:36.625, 13 %, 129941 MiB
2026/12/08 19:39:37.625, 25 %, 129941 MiB
2026/12/08 19:39:38.625, 26 %, 129941 MiB
2026/12/08 19:39:39.626, 13 %, 129941 MiB
2026/12/08 19:39:40.626, 24 %, 129941 MiB
2026/12/08 19:39:41.626, 26 %, 129941 MiB
2026/12/08 19:39:42.626, 32 %, 129941 MiB
2026/12/08 19:39:43.626, 26 %, 129941 MiB
2026/12/08 19:39:44.626, 26 %, 129941 MiB
2026/12/08 19:39:45.626, 25 %, 129941 MiB
2026/12/08 19:39:46.627, 25 %, 129941 MiB
2026/12/08 19:39:47.627, 22 %, 129941 MiB
2026/12/08 19:39:48.627, 24 %, 129941 MiB
2026/12/08 19:39:49.627, 24 %, 129941 MiB
2026/12/08 19:39:50.627, 24 %, 129941 MiB
2026/12/08 19:39:51.627, 26 %, 129941 MiB
2026/12/08 19:39:52.628, 26 %, 129941 MiB
2026/12/08 19:39:53.628, 27 %, 129941 MiB
2026/12/08 19:39:54.628, 31 %, 129941 MiB
2026/12/08 19:39:55.628, 26 %, 129941 MiB
2026/12/08 19:39:56.628, 0 %, 129941 MiB
2026/12/08 19:39:57.628, 53 %, 129941 MiB
2026/12/08 19:39:58.629, 38 %, 129941 MiB
2026/12/08 19:39:59.629, 35 %, 129941 MiB
2026/12/08 19:40:00.629, 39 %, 129941 MiB
2026/12/08 19:40:01.629, 43 %, 129941 MiB
2026/12/08 19:40:02.629, 41 %, 129941 MiB
2026/12/08 19:40:03.629, 39 %, 129941 MiB
2026/12/08 19:40:04.629, 46 %, 129941 MiB
2026/12/08 19:40:05.630, 46 %, 129941 MiB
2026/12/08 19:40:06.630, 42 %, 129941 MiB
2026/12/08 19:40:07.630, 43 %, 129941 MiB
2026/12/08 19:40:08.630, 44 %, 129941 MiB
2026/12/08 19:40:09.630, 34 %, 129941 MiB
2026/12/08 19:40:10.630, 29 %, 129941 MiB
2026/12/08 19:40:11.631, 37 %, 129941 MiB
2026/12/08 19:40:12.631, 35 %, 129941 MiB
2026/12/08 19:40:13.631, 44 %, 129941 MiB
2026/12/08 19:40:14.631, 44 %, 129941 MiB
2026/12/08 19:40:15.631, 36 %, 129941 MiB
2026/12/08 19:40:16.632, 19 %, 129941 MiB
2026/12/08 19:40:17.632, 42 %, 129941 MiB
2026/12/08 19:40:18.632, 41 %, 129941 MiB
2026/12/08 19:40:19.632, 44 %, 129941 MiB
2026/12/08 19:40:20.632, 42 %, 129941 MiB
2026/12/08 19:40:21.633, 32 %, 129941 MiB
2026/12/08 19:40:22.633, 44 %, 129941 MiB
2026/12/08 19:40:23.633, 47 %, 129941 MiB
2026/12/08 19:40:24.633, 51 %, 129941 MiB
2026/12/08 19:40:25.633, 60 %, 129941 MiB
2026/12/08 19:40:26.633, 35 %, 129941 MiB
2026/12/08 19:40:27.634, 37 %, 129941 MiB
2026/12/08 19:40:28.634, 35 %, 129941 MiB
2026/12/08 19:40:29.634, 37 %, 129941 MiB
2026/12/08 19:40:30.634, 41 %, 129941 MiB
2026/12/08 19:40:31.634, 42 %, 129941 MiB
2026/12/08 19:40:32.634, 42 %, 129941 MiB
2026/12/08 19:40:33.635, 46 %, 129941 MiB
2026/12/08 19:40:34.635, 21 %, 129941 MiB
2026/12/08 19:40:35.635, 42 %, 129941 MiB
2026/12/08 19:40:36.635, 44 %, 129941 MiB
2026/12/08 19:40:37.635, 11 %, 129941 MiB
2026/12/08 19:40:38.635, 65 %, 129941 MiB
2026/12/08 19:40:39.636, 24 %, 129941 MiB
2026/12/08 19:40:40.636, 34 %, 129941 MiB
2026/12/08 19:40:41.636, 35 %, 129941 MiB
2026/12/08 19:40:42.636, 44 %, 129941 MiB
2026/12/08 19:40:43.636, 40 %, 129941 MiB
2026/12/08 19:40:44.636, 41 %, 129941 MiB
2026/12/08 19:40:45.637, 44 %, 129941 MiB
2026/12/08 19:40:46.637, 43 %, 129941 MiB
2026/12/08 19:40:47.637, 10 %, 129941 MiB
2026/12/08 19:40:48.637, 43 %, 129941 MiB
2026/12/08 19:40:49.637, 43 %, 129941 MiB
2026/12/08 19:40:50.638, 44 %, 129941 MiB
2026/12/08 19:40:51.638, 47 %, 129941 MiB
2026/12/08 19:40:52.638, 50 %, 129941 MiB
2026/12/08 19:40:53.638, 59 %, 129941 MiB
2026/12/08 19:40:54.638, 34 %, 129941 MiB
2026/12/08 19:40:55.638, 38 %, 129941 MiB
2026/12/08 19:40:56.639, 44 %, 129941 MiB
2026/12/08 19:40:57.639, 43 %, 129941 MiB
2026/12/08 19:40:58.639, 36 %, 129941 MiB
2026/12/08 19:40:59.639, 39 %, 129941 MiB
2026/12/08 19:41:00.639, 45 %, 129941 MiB
2026/12/08 19:41:01.639, 46 %, 129941 MiB
2026/12/08 19:41:02.640, 17 %, 129941 MiB
2026/12/08 19:41:03.640, 45 %, 129941 MiB
2026/12/08 19:41:04.640, 45 %, 129941 MiB
2026/12/08 19:41:05.640, 46 %, 129941 MiB
2026/12/08 19:41:06.640, 48 %, 129941 MiB
2026/12/08 19:41:07.641, 38 %, 129941 MiB
2026/12/08 19:41:08.641, 29 %, 129941 MiB
2026/12/08 19:41:09.641, 36 %, 129941 MiB
2026/12/08 19:41:10.641, 27 %, 129941 MiB
2026/12/08 19:41:11.641, 43 %, 129941 MiB
2026/12/08 19:41:12.641, 45 %, 129941 MiB
2026/12/08 19:41:13.642, 42 %, 129941 MiB
2026/12/08 19:41:14.642, 24 %, 129941 MiB
2026/12/08 19:41:15.642, 47 %, 129941 MiB
2026/12/08 19:41:16.642, 27 %, 129941 MiB
2026/12/08 19:41:17.642, 47 %, 129941 MiB
2026/12/08 19:41:18.642, 46 %, 129941 MiB
2026/12/08 19:41:19.643, 62 %, 129941 MiB
2026/12/08 19:41:20.643, 52 %, 129941 MiB
2026/12/08 19:41:21.643, 36 %, 129941 MiB
2026/12/08 19:41:22.643, 44 %, 129941 MiB
2026/12/08 19:41:23.643, 40 %, 129941 MiB
2026/12/08 19:41:24.643, 38 %, 129941 MiB
2026/12/08 19:41:25.644, 23 %, 129941 MiB
2026/12/08 19:41:26.644, 40 %, 129941 MiB
2026/12/08 19:41:27.644, 31 %, 129941 MiB
2026/12/08 19:41:28.644, 42 %, 129941 MiB
2026/12/08 19:41:29.644, 29 %, 129941 MiB
2026/12/08 19:41:30.644, 44 %, 129941 MiB
2026/12/08 19:41:31.645, 21 %, 129941 MiB
2026/12/08 19:41:32.645, 47 %, 129941 MiB
2026/12/08 19:41:33.645, 63 %, 129941 MiB
2026/12/08 19:41:34.645, 35 %, 129941 MiB
2026/12/08 19:41:35.645, 43 %, 129941 MiB
2026/12/08 19:41:36.645, 28 %, 129941 MiB
2026/12/08 19:41:37.645, 42 %, 129941 MiB
2026/12/08 19:41:38.646, 36 %, 129941 MiB
2026/12/08 19:41:39.646, 42 %, 129941 MiB
2026/12/08 19:41:40.646, 44 %, 129941 MiB
2026/12/08 19:41:41.646, 42 %, 129941 MiB
2026/12/08 19:41:42.646, 42 %, 129941 MiB
2026/12/08 19:41:43.647, 46 %, 129941 MiB
2026/12/08 19:41:44.647, 47 %, 129941 MiB
2026/12/08 19:41:45.647, 48 %, 129941 MiB
2026/12/08 19:41:46.647, 66 %, 129941 MiB
2026/12/08 19:41:47.647, 30 %, 129941 MiB
2026/12/08 19:41:48.648, 36 %, 129941 MiB
2026/12/08 19:41:49.648, 44 %, 129941 MiB
2026/12/08 19:41:50.648, 36 %, 129941 MiB
2026/12/08 19:41:51.648, 45 %, 129941 MiB
2026/12/08 19:41:52.648, 45 %, 129941 MiB
2026/12/08 19:41:53.648, 44 %, 129941 MiB
2026/12/08 19:41:54.649, 47 %, 129941 MiB
2026/12/08 19:41:55.649, 47 %, 129941 MiB
2026/12/08 19:41:56.649, 43 %, 129941 MiB
2026/12/08 19:41:57.649, 45 %, 129941 MiB
2026/12/08 19:41:58.649, 46 %, 129941 MiB
2026/12/08 19:41:59.649, 22 %, 129941 MiB
2026/12/08 19:42:00.650, 57 %, 129943 MiB
2026/12/08 19:42:01.650, 34 %, 129943 MiB
2026/12/08 19:42:02.650, 26 %, 129943 MiB
2026/12/08 19:42:03.650, 38 %, 129943 MiB
2026/12/08 19:42:04.650, 18 %, 129943 MiB
2026/12/08 19:42:05.651, 43 %, 129943 MiB
2026/12/08 19:42:06.651, 20 %, 129943 MiB
2026/12/08 19:42:07.651, 44 %, 129943 MiB
2026/12/08 19:42:08.651, 42 %, 129943 MiB
2026/12/08 19:42:09.651, 10 %, 129943 MiB
2026/12/08 19:42:10.652, 46 %, 129943 MiB
2026/12/08 19:42:11.652, 46 %, 129943 MiB
2026/12/08 19:42:12.652, 23 %, 129943 MiB
2026/12/08 19:42:13.652, 47 %, 129943 MiB
2026/12/08 19:42:14.652, 49 %, 129943 MiB
2026/12/08 19:42:15.653, 33 %, 129943 MiB
2026/12/08 19:42:16.653, 11 %, 129943 MiB
2026/12/08 19:42:17.653, 39 %, 129943 MiB
2026/12/08 19:42:18.653, 9 %, 129943 MiB
2026/12/08 19:42:19.653, 37 %, 129943 MiB
2026/12/08 19:42:20.654, 29 %, 129943 MiB
2026/12/08 19:42:21.654, 41 %, 129943 MiB
2026/12/08 19:42:22.654, 46 %, 129943 MiB
2026/12/08 19:42:23.654, 42 %, 129943 MiB
2026/12/08 19:42:24.654, 42 %, 129943 MiB
2026/12/08 19:42:25.654, 44 %, 129943 MiB
2026/12/08 19:42:26.655, 44 %, 129943 MiB
2026/12/08 19:42:27.655, 47 %, 129943 MiB
2026/12/08 19:42:28.655, 48 %, 129943 MiB
2026/12/08 19:42:29.655, 37 %, 129943 MiB
2026/12/08 19:42:30.655, 41 %, 129943 MiB
2026/12/08 19:42:31.656, 41 %, 129943 MiB
2026/12/08 19:42:32.656, 36 %, 129943 MiB
2026/12/08 19:42:33.656, 43 %, 129943 MiB
2026/12/08 19:42:34.656, 43 %, 129943 MiB
2026/12/08 19:42:35.656, 43 %, 129943 MiB
2026/12/08 19:42:36.657, 27 %, 129943 MiB
2026/12/08 19:42:37.657, 45 %, 129943 MiB
2026/12/08 19:42:38.657, 42 %, 129943 MiB
2026/12/08 19:42:39.657, 45 %, 129943 MiB
2026/12/08 19:42:40.657, 45 %, 129943 MiB
2026/12/08 19:42:41.658, 35 %, 129943 MiB
2026/12/08 19:42:42.658, 47 %, 129943 MiB
2026/12/08 19:42:43.658, 15 %, 129943 MiB
2026/12/08 19:42:44.658, 39 %, 129943 MiB
2026/12/08 19:42:45.658, 31 %, 129943 MiB
2026/12/08 19:42:46.659, 37 %, 129943 MiB
2026/12/08 19:42:47.659, 40 %, 129943 MiB
2026/12/08 19:42:48.659, 45 %, 129943 MiB
2026/12/08 19:42:49.659, 34 %, 129943 MiB
2026/12/08 19:42:50.659, 44 %, 129943 MiB
2026/12/08 19:42:51.659, 24 %, 129943 MiB
2026/12/08 19:42:52.660, 43 %, 129943 MiB
2026/12/08 19:42:53.660, 46 %, 129943 MiB
2026/12/08 19:42:54.660, 46 %, 129943 MiB
2026/12/08 19:42:55.660, 44 %, 129943 MiB
2026/12/08 19:42:56.660, 58 %, 129943 MiB
2026/12/08 19:42:57.660, 30 %, 129943 MiB
2026/12/08 19:42:58.661, 38 %, 129943 MiB
2026/12/08 19:42:59.661, 35 %, 129943 MiB
2026/12/08 19:43:00.661, 45 %, 129943 MiB
2026/12/08 19:43:01.661, 37 %, 129943 MiB
2026/12/08 19:43:02.661, 45 %, 129943 MiB
2026/12/08 19:43:03.661, 41 %, 129943 MiB
2026/12/08 19:43:04.662, 41 %, 129943 MiB
2026/12/08 19:43:05.662, 31 %, 129943 MiB
2026/12/08 19:43:06.662, 42 %, 129943 MiB
2026/12/08 19:43:07.662, 22 %, 129943 MiB
2026/12/08 19:43:08.662, 46 %, 129943 MiB
2026/12/08 19:43:09.663, 65 %, 129943 MiB
2026/12/08 19:43:10.663, 41 %, 129943 MiB
2026/12/08 19:43:11.663, 41 %, 129943 MiB
2026/12/08 19:43:12.663, 35 %, 129943 MiB
2026/12/08 19:43:13.663, 38 %, 129943 MiB
2026/12/08 19:43:14.663, 36 %, 129943 MiB
2026/12/08 19:43:15.663, 45 %, 129943 MiB
2026/12/08 19:43:16.664, 20 %, 129943 MiB
2026/12/08 19:43:17.664, 43 %, 129943 MiB
2026/12/08 19:43:18.664, 24 %, 129943 MiB
2026/12/08 19:43:19.664, 42 %, 129943 MiB
2026/12/08 19:43:20.664, 47 %, 129943 MiB
2026/12/08 19:43:21.664, 45 %, 129943 MiB
2026/12/08 19:43:22.665, 50 %, 129943 MiB
2026/12/08 19:43:23.665, 55 %, 129943 MiB
2026/12/08 19:43:24.665, 26 %, 129943 MiB
2026/12/08 19:43:25.665, 42 %, 129943 MiB
2026/12/08 19:43:26.665, 28 %, 129943 MiB
2026/12/08 19:43:27.666, 45 %, 129943 MiB
2026/12/08 19:43:28.666, 44 %, 129943 MiB
2026/12/08 19:43:29.666, 39 %, 129943 MiB
2026/12/08 19:43:30.666, 46 %, 129943 MiB
2026/12/08 19:43:31.666, 35 %, 129943 MiB
2026/12/08 19:43:32.667, 45 %, 129943 MiB
2026/12/08 19:43:33.667, 43 %, 129943 MiB
2026/12/08 19:43:34.667, 45 %, 129943 MiB
2026/12/08 19:43:35.667, 47 %, 129943 MiB
2026/12/08 19:43:36.667, 56 %, 129943 MiB
2026/12/08 19:43:37.667, 31 %, 129943 MiB
2026/12/08 19:43:38.667, 41 %, 129943 MiB
2026/12/08 19:43:39.668, 44 %, 129943 MiB
2026/12/08 19:43:40.669, 36 %, 129943 MiB
2026/12/08 19:43:41.669, 36 %, 129943 MiB
2026/12/08 19:43:42.669, 39 %, 129943 MiB
2026/12/08 19:43:43.669, 41 %, 129943 MiB
2026/12/08 19:43:44.669, 42 %, 129943 MiB
2026/12/08 19:43:45.669, 42 %, 129943 MiB
2026/12/08 19:43:46.670, 43 %, 129943 MiB
2026/12/08 19:43:47.670, 45 %, 129943 MiB
2026/12/08 19:43:48.670, 47 %, 129943 MiB
2026/12/08 19:43:49.670, 44 %, 129943 MiB
2026/12/08 19:43:50.670, 31 %, 129943 MiB
2026/12/08 19:43:51.671, 33 %, 129943 MiB
2026/12/08 19:43:52.671, 21 %, 129943 MiB
2026/12/08 19:43:53.671, 36 %, 129943 MiB
2026/12/08 19:43:54.671, 8 %, 129943 MiB
2026/12/08 19:43:55.671, 39 %, 129943 MiB
2026/12/08 19:43:56.671, 36 %, 129943 MiB
2026/12/08 19:43:57.672, 41 %, 129943 MiB
2026/12/08 19:43:58.672, 42 %, 129943 MiB
2026/12/08 19:43:59.672, 19 %, 129943 MiB
2026/12/08 19:44:00.672, 42 %, 129943 MiB
2026/12/08 19:44:01.672, 46 %, 129943 MiB
2026/12/08 19:44:02.672, 22 %, 129943 MiB
2026/12/08 19:44:03.673, 55 %, 129943 MiB
2026/12/08 19:44:04.673, 59 %, 129943 MiB
2026/12/08 19:44:05.673, 38 %, 129943 MiB
2026/12/08 19:44:06.673, 17 %, 129943 MiB
2026/12/08 19:44:07.673, 41 %, 129943 MiB
2026/12/08 19:44:08.674, 23 %, 129943 MiB
2026/12/08 19:44:09.675, 38 %, 129943 MiB
2026/12/08 19:44:10.675, 37 %, 129943 MiB
2026/12/08 19:44:11.676, 44 %, 129943 MiB
2026/12/08 19:44:12.676, 43 %, 129943 MiB
2026/12/08 19:44:13.676, 4 %, 129943 MiB
2026/12/08 19:44:14.676, 42 %, 129943 MiB
2026/12/08 19:44:15.676, 45 %, 129943 MiB
2026/12/08 19:44:16.676, 29 %, 129943 MiB
2026/12/08 19:44:17.677, 46 %, 129943 MiB
2026/12/08 19:44:18.677, 48 %, 129943 MiB
2026/12/08 19:44:19.677, 38 %, 129943 MiB
2026/12/08 19:44:20.677, 12 %, 129943 MiB
2026/12/08 19:44:21.677, 39 %, 129943 MiB
2026/12/08 19:44:22.677, 25 %, 129943 MiB
2026/12/08 19:44:23.678, 41 %, 129943 MiB
2026/12/08 19:44:24.678, 27 %, 129943 MiB
2026/12/08 19:44:25.678, 43 %, 129943 MiB
2026/12/08 19:44:26.678, 31 %, 129943 MiB
2026/12/08 19:44:27.678, 42 %, 129943 MiB
2026/12/08 19:44:28.678, 42 %, 129943 MiB
2026/12/08 19:44:29.679, 45 %, 129943 MiB
2026/12/08 19:44:30.679, 45 %, 129943 MiB
2026/12/08 19:44:31.679, 23 %, 129943 MiB
2026/12/08 19:44:32.679, 45 %, 129943 MiB
2026/12/08 19:44:33.679, 15 %, 129943 MiB
2026/12/08 19:44:34.680, 37 %, 129943 MiB
2026/12/08 19:44:35.680, 41 %, 129943 MiB
2026/12/08 19:44:36.680, 42 %, 129943 MiB
2026/12/08 19:44:37.680, 41 %, 129943 MiB
2026/12/08 19:44:38.680, 41 %, 129943 MiB
2026/12/08 19:44:39.681, 41 %, 129943 MiB
2026/12/08 19:44:40.681, 46 %, 129943 MiB
2026/12/08 19:44:41.682, 31 %, 129943 MiB
2026/12/08 19:44:42.682, 43 %, 129943 MiB
2026/12/08 19:44:43.682, 31 %, 129943 MiB
2026/12/08 19:44:44.682, 46 %, 129943 MiB
2026/12/08 19:44:45.682, 52 %, 129943 MiB
2026/12/08 19:44:46.682, 61 %, 129943 MiB
2026/12/08 19:44:47.683, 31 %, 129943 MiB
2026/12/08 19:44:48.683, 35 %, 129943 MiB
2026/12/08 19:44:49.683, 18 %, 129943 MiB
2026/12/08 19:44:50.683, 36 %, 129943 MiB
2026/12/08 19:44:51.683, 36 %, 129943 MiB
2026/12/08 19:44:52.684, 42 %, 129943 MiB
2026/12/08 19:44:53.684, 43 %, 129943 MiB
2026/12/08 19:44:54.684, 41 %, 129943 MiB
2026/12/08 19:44:55.684, 16 %, 129943 MiB
2026/12/08 19:44:56.684, 45 %, 129943 MiB
2026/12/08 19:44:57.684, 43 %, 129943 MiB
2026/12/08 19:44:58.685, 28 %, 129943 MiB
2026/12/08 19:44:59.685, 51 %, 129943 MiB
2026/12/08 19:45:00.685, 60 %, 129943 MiB
2026/12/08 19:45:01.685, 39 %, 129943 MiB
2026/12/08 19:45:02.685, 35 %, 129943 MiB
2026/12/08 19:45:03.686, 41 %, 129943 MiB
2026/12/08 19:45:04.686, 39 %, 129943 MiB
2026/12/08 19:45:05.686, 22 %, 129943 MiB
2026/12/08 19:45:06.686, 42 %, 129943 MiB
2026/12/08 19:45:07.686, 22 %, 129943 MiB
2026/12/08 19:45:08.686, 42 %, 129943 MiB
2026/12/08 19:45:09.687, 35 %, 129943 MiB
2026/12/08 19:45:10.687, 43 %, 129943 MiB
2026/12/08 19:45:11.687, 45 %, 129943 MiB
2026/12/08 19:45:12.687, 47 %, 129943 MiB
2026/12/08 19:45:13.688, 61 %, 129943 MiB
2026/12/08 19:45:14.688, 36 %, 129943 MiB
2026/12/08 19:45:15.688, 35 %, 129943 MiB
2026/12/08 19:45:16.688, 35 %, 129943 MiB
2026/12/08 19:45:17.688, 43 %, 129943 MiB
2026/12/08 19:45:18.688, 36 %, 129943 MiB
2026/12/08 19:45:19.689, 45 %, 129943 MiB
2026/12/08 19:45:20.689, 28 %, 129943 MiB
2026/12/08 19:45:21.689, 42 %, 129943 MiB
2026/12/08 19:45:22.689, 22 %, 129943 MiB
2026/12/08 19:45:23.689, 43 %, 129943 MiB
2026/12/08 19:45:24.690, 24 %, 129943 MiB
2026/12/08 19:45:25.690, 47 %, 129943 MiB
2026/12/08 19:45:26.690, 63 %, 129943 MiB
2026/12/08 19:45:27.690, 38 %, 129943 MiB
2026/12/08 19:45:28.690, 43 %, 129943 MiB
2026/12/08 19:45:29.691, 35 %, 129943 MiB
2026/12/08 19:45:30.691, 40 %, 129943 MiB
2026/12/08 19:45:31.691, 40 %, 129943 MiB
2026/12/08 19:45:32.691, 34 %, 129943 MiB
2026/12/08 19:45:33.691, 41 %, 129943 MiB
2026/12/08 19:45:34.692, 32 %, 129943 MiB
2026/12/08 19:45:35.692, 42 %, 129943 MiB
2026/12/08 19:45:36.692, 43 %, 129943 MiB
2026/12/08 19:45:37.692, 45 %, 129943 MiB
2026/12/08 19:45:38.692, 24 %, 129943 MiB
2026/12/08 19:45:39.692, 48 %, 129943 MiB
2026/12/08 19:45:40.693, 48 %, 129943 MiB
2026/12/08 19:45:41.693, 48 %, 129943 MiB
2026/12/08 19:45:42.693, 35 %, 0 MiB
```

## The figures

`python3 -I model/m25_h200.py`, on this record:

```
== research/runs/M25-card.md: NVIDIA H200, 15 CPUs (Intel(R) Xeon(R) Platinum 8468); the card's check passed before any time was taken
   the full request (the lookups' inputs laid out on the card, 0 domains counted again on the CPUs): the witness 34.833 s, the proof 48.987 s, SP1's compressed proof 27.793 s: 111.614 s (measured); the proof 6,295,904 bytes, the bytes of M21's proof (its SHA-256), accepted natively, SP1's proof VERIFIED on the card's machine and on the laptop; the card's peak 33,417 MB of 150,121 MB
   the witness (measured): the forward pass of crates/model 5.702 s; the cells and the products' outputs 24.212 s; the uses of the tables' rows 4.901 s; the table of exceptions 0.007 s
   the proof by phase (measured): commitment of the request 15.426 s; the trees' leaves 0.382 s; lookup arguments 2.902 s; zero-checks 6.274 s; products 5.339 s; batching 2.982 s; opening of the request 8.105 s; opening of R 7.536 s
== serving GPT-2 124M at full load on one GPU (wall times, requests and tokens measured; the rest derived)
  512 + 512 tokens, max_num_seqs 256: 3 timed runs of 2,048 requests, 1,048,576 reply tokens each; wall time 29.593 to 29.674 s, mean 29.642 s
      1.4474e-02 GPU-seconds per reply (runs 1.4450e-02 to 1.4489e-02); 35,375 reply tokens and 69.1 replies per second
  512 + 512 tokens, max_num_seqs 1024: 3 timed runs of 8,192 requests, 4,194,304 reply tokens each; wall time 109.067 to 110.212 s, mean 109.827 s
      1.3407e-02 GPU-seconds per reply (runs 1.3314e-02 to 1.3454e-02); 38,190 reply tokens and 74.6 replies per second
== b, the GPU-seconds a served reply of 512 tokens on this machine: 0.013407 at max_num_seqs 1024, the faster of 256, 1024 (derived: the mean of its timed runs, the slowest 1.010 times the fastest); 0.013940 over all 6 timed runs; the benchmark's time for an H200 is 0.010218 (asserted, not reproduced): this machine's b is 1.312 times it
-- the request on this H200, both halves measured on one machine: 111.614 s over 0.013407 GPU-seconds of serving: 8,325 times serving (derived), within the goal of 10,000; over all 6 timed runs, 8,007 times
   over the benchmark's serving time (asserted), as M21's multiple was taken: 10,923 times; M21's run, on another machine with an H200: 485.761 s, 47,538 times; this run's time is 0.230 of M21's (derived; two machines)
   the control between the two machines: SP1's smallest compressed proof took 1.557 s here and 1.653 s on M21's machine, 0.942 times (measured; derived). No control is needed between the two halves of this multiple: one machine
== the GPU in the samples of nvidia-smi, one about every second (measured; counts and averages derived)
  780 samples from 2026/12/08 19:32:43.216 to 2026/12/08 19:45:42.693; 753 of them with GPU memory in use, in 2 stretches
  stretch 1, 2026/12/08 19:33:00.556 to 2026/12/08 19:37:24.600: 265 samples, utilisation 31.6 % on average, 90 % or more in 1, 70 % or more in 1, 0 % in 11; at most 129,841 MiB
  stretch 2, 2026/12/08 19:37:34.602 to 2026/12/08 19:45:41.693: 488 samples, utilisation 33.6 % on average, 90 % or more in 0, 70 % or more in 0, 0 % in 6; at most 129,943 MiB
  all stretches: utilisation 32.9 % on average, 90 % or more in 1 of 753 samples. The stretches include loading the model, warming up and the requests served alone, not only the timed runs
== B's stop rule (D-025), GPT-2 124M over 20,000 times serving on every card timed: not met (the H200 8,325 times, the L40S 4,045 times)
== GPU-hours of items 16 to 19 (derived from the records' MACHINE lines: each machine from its creation to its release, as the laptop's clock read them; not a billed figure): NVIDIA H200 0.634 (card1, research/runs/M25-card.md); NVIDIA L40S 0.276 (stopped-at-the-check, research/runs/M22-card.md); NVIDIA L40S 0.599 (card1, research/runs/M22-card.md); in all 1.509 of the cap of 4
```

The H200's part of `python3 -I model/m24_guest.py`, the lighter guest on this card's proof:

```
== the guest's prover gas on the H200's proof, a piece of 2^28, the proof of research/runs/M21-card.md byte for byte (measured on the laptop):
   | Stage | M19's guest | This guest | The second over the first |
   |---|---|---|---|
   | read | 4,257 | 4,111 | 0.966 |
   | claim | 61,244,369 | 21,327,772 | 0.348 |
   | lookup arguments | 19,595,677 | 19,852,327 | 1.013 |
   | zero-checks | 56,789,885 | 39,235,457 | 0.691 |
   | products | 12,106,070 | 4,359,750 | 0.360 |
   | batching | 51,475,543 | 28,971,544 | 0.563 |
   | opening of the request | 23,870,072 | 23,889,936 | 1.001 |
   | opening of R | 13,302,289 | 13,323,091 | 1.002 |
   | every stage, as SP1 reports it | 238,388,162 | 150,963,988 | 0.633 |
   with the input rows SP1's report leaves out (derived): 247,129,191 PGU with M19's guest and 159,705,017 PGU with this one, 0.646 of it, in the form of one tree an argument (the form the slice's verifier runs since Q35), at a piece of 2^28: 0.53 of D-024's line (3.00 x 10^8 PGU) in this form and at this piece, where M19's guest was at 0.82
   the reported gas is 87,424,174 PGU less with this guest; this guest's stage of the lookup arguments is 19,852,327 PGU (derived; measured)
   SP1's compressed proof of the guest's run on the H200 (measured, one proof each, two machines): 41.334 s with M19's guest (M21-card.md) and 27.793 s with this one, 0.672 of it; SP1's smallest proof on the two machines, the control: 1.653 s and 1.557 s, 0.942 times; the reported gas a second of SP1's step: 5,767,363 PGU and 5,431,727 PGU (derived)
```
