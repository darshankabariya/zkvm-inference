# Milestone M16: build B's passes timed on one L40S and one H200 (roadmap item 13)

**State, 8 Dec 2026: done. On each card the bench's 29 checks passed, each kernel bit for bit against the host's
code, and every pass was then timed at the size of a full request's column; SP1's smallest compressed proof was made
and verified on both machines. From those times `python3 -I model/m16_cards.py` projects GPT-2 124M's full request of
512 + 512 tokens at 1,117 times serving on the L40S and 2,760 times on the H200, with the lookup arguments of one
instance each, a form that no code has built (Q35); in the two forms the slice's code gives, 1,834 and 2,248 times on
the L40S and 4,461 and 5,689 times on the H200. All of them are projected. B's stop rule, over 20,000 times serving on
every card timed, is not met.** No full request of build B was proved: each figure of a full request below is
projected from unit times measured on a card, from counts derived by `model/stage4_b.py`, and, for the work the bench
does not time, from the share of the card's peak rates that the serving run reached, which is an assumption and not a
bound.

No security claim is made for anything in this record. `bench check` compares the card's results with the host's on
the inputs it tries, and nothing more. That SP1's verifier accepted the smallest proof says what `VERIFIED` says in
`README.md`, of that proof only.

Every number below is measured, with the output it comes from in this record, or derived or projected by
`python3 -I model/m16_cards.py` (section "The projection"), which says which beside each figure. One run was made on
each card, on one machine of each, on 7 Dec 2026 between 20:38 and 20:59 UTC; the machines' clocks print UTC.

Gemma 3 270M is Google's model, released under the Gemma Terms of Use (https://ai.google.dev/gemma/terms); whoever
runs `scripts/m10-setup.sh` is bound by those terms. The bench uses only its layer shapes.

## What the run measured

| | The L40S | The H200 | Grade |
|---|---|---|---|
| The card | NVIDIA L40S, 46,068 MiB, compute capability 8.9 | NVIDIA H200, 143,771 MiB, compute capability 9.0 | measured (`nvidia-smi`) |
| The driver, and the CUDA version it reports | 610.57.04, 13.3 | 595.112.07, 13.2 | measured |
| CPUs the container may use, and its quota; the 15 the run was bound to | 128 (Xeon Gold 6430), 30.72; CPUs 0 to 14 | 224 (Xeon Platinum 8570), 26.88; CPUs 0 to 14 | measured |
| The bench built by nvcc 12.9 (V12.9.86) with `-O3` | 16 s, for `sm_89` | 19 s, for `sm_90` | measured |
| `bench check`: each kernel against the host's code, and the 8-bit product against integer sums | 29 checks passed, none failed | 29 checks passed, none failed | measured |
| `bench time`: every pass, five timed runs after one not counted | 7 s in all | 8 s in all | measured |
| The 8-bit product at GPT-2 124M's three layer shapes on 1,024 positions, the lowest rate | 98.30 x 10^12 multiply-accumulates a second, exact | 103.00 x 10^12, exact | measured |
| SP1's smallest compressed proof (`prove_s`), made and verified on the machine | 1.788 s | 2.669 s | measured |
| The control: that time over the 1.606 s of M12's third machine, whose serving time the L40S's multiples divide by | 1.113 | none: the H200's serving time is asserted | derived |
| GPT-2 124M's full request, lookup arguments of one instance each: the tensor proof; SP1's own part; in all | 15.57 s; 13.99 s; 29.56 s | 13.33 s; 14.87 s; 28.20 s | projected |
| **Its multiple of serving**, in that form | **1,117 times** | **2,760 times** | projected |
| The same in the two forms the slice's code gives: every side padded; with boxes | 1,834 and 2,248 times | 4,461 and 5,689 times | projected |
| Gemma 3 270M's full request, one instance each: in all; its multiple of serving | 40.92 s; 1,047 times (1,681 and 1,985 times in the slice's two forms) | not projected: no serving time of it on this card | projected |

A multiple is of one request proved alone, over the serving time of a reply: for the L40S that of M12's third machine
(measured), for the H200 the benchmark's (asserted). The work the bench does not time is in each multiple at the
serving run's share of the card's peak rates, an assumption and not a bound.

What this shows:

- **The bench builds and agrees on both cards.** nvcc built `crates/tensor-gpu/cuda/bench.cu` at the first attempt on
  each card; every kernel gave the host's results on the inputs `bench check` tries, and every 8-bit product the
  timing took was exact on the entries it checks (`exact=yes`).
- **Measured units in place of an assumed share.** For the same counts, `model/stage4_b.py` estimates every part at
  the share of the datasheet's rates that the serving run reached: 198 s for GPT-2 124M's tensor proof on the L40S
  and 130 s on the H200, 7,987 and 14,102 times serving in the same form (projected). With the bench's times the
  tensor proof is 15.57 s and 13.33 s. What the bench does not time, the witness's other operations and the lookups'
  bytes, is still taken at that share: 5.750 s of the L40S's 15.57 s, and 6.394 s of the H200's 13.33 s.
- **SP1's own part is now about half of each total**: 13.99 of the 29.56 s on the L40S and 14.87 of the 28.20 s on
  the H200. Most of it is the verifier's gas at M12's rate, 12.20 s (projected), in the form no code has built. In the
  two forms the slice's code gives, SP1's part is 21.90 and 43.92 s on the L40S, beside a tensor proof of 15.57 s. So
  how a full request's lookup arguments are verified (Q35) now matters to the multiple as much as the tensor passes
  do.

What it does not show:

- **No full request was proved.** The projection assumes that each pass's time grows with its count of units, that
  the passes add, and that the bench's kernels, written to be read and not tuned, take what the prover's would. Each
  pass ran alone, on synthetic input, at the size of one column (2^24 elements, its codeword 2^25). The witness's other
  operations and the lookups' bytes were not timed (above).
- **Machines differ.** The L40S's multiples divide by the serving time of M12's third machine, another machine with
  the same card; this machine took 1.113 times as long as that one for SP1's smallest proof (the control), which does
  not change the multiples. The H200's multiple divides by a serving time that is asserted, and has no control. The two
  cards were on two machines, and no control sets one beside the other: this record compares no time of one card with
  a time of the other.
- **One run on each card, on one machine of each.** A time is the median of five runs within that run.
- **Nothing here predicts another card.**

## How it was run

- **The code.** Commit `2cfe47c`, the head of the pull request that changed the kit after its review, before that
  pull request was merged. `scripts/m16-bundle.sh --with-sp1` on the laptop ran `scripts/m16-local.sh`, which passed,
  and wrote `out/m16/m16-bundle.tar`: 148,654,080 bytes, SHA-256
  `a76ac51d6e92b06cd34fc627101a3feeafc50cd09849d16415a8fa31fe9e4f75`. It held the bench's code and the three scripts
  its run reads, and the bundle of M5 for SP1's smallest proof without the documents, the plan, the records, `model/`
  and build B's crates. It also held `tests/m16/test_scripts.py`, which no step on a card reads; `scripts/m16-paths.sh`
  leaves it out since this record.
- **The machines.** Each a rented machine with one card, a container of the image
  `nvidia/cuda:12.9.1-devel-ubuntu24.04` with 60 GB of disk. Before the bundle was copied to it, commands outside this
  repository checked the card and its compute capability, nvcc, that the loader knew cuBLAS, the CPUs, `/dev/shm`, the
  disk, and that the hosts M5's set-up downloads from answered. The bundle's SHA-256 was compared on the machine, and
  the run started there with:

  ```
  cd ~ && tar xf m16-bundle.tar && cd m16-bundle
  export PATH=/usr/local/cuda/bin:$PATH
  bash m16-gpu.sh --with-sp1
  ```

  The loader knew cuBLAS on both machines, so `LD_LIBRARY_PATH` was left as it was. `scripts/m16-gpu.sh` ran the bench
  under `taskset` on the 15 CPUs, as `bench info`, `bench check` and `bench time --reps 5`, and SP1's smallest proof
  through `scripts/m5-gpu-setup.sh` and `scripts/m5-gpu-run.sh smallest --foreground --cpus 15 --label q28`. The
  laptop copied `m16-results.tar` and `m16-gpu.log` once the log's last line was `M16 GPU DONE`, then released the
  machine.
- **What did not go as planned.** The host of the first L40S machine went offline while the bundle was being copied to
  it, before anything ran; that machine was released and a second L40S rented. The H200 was rented once the L40S's
  `bench check` had passed. Copying the bundle took 29 s to the second L40S and 648 s to the H200, whose card waited
  meanwhile. All three machines count in the GPU-hours.
- Nothing of the rental but its GPU-hours is in this record (D-014).

## The machines

One line a rented machine: the laptop's clock (UTC) just after the command that created it returned, and just after
the command that released it returned; `run` names the card's section of its run, or `none`. `model/m16_cards.py`
derives the GPU-hours from these lines: 0.576 in all, of the cap of 2 that the maintainer set before the rental
(derived; not a billed figure).

```
MACHINE card="NVIDIA L40S" created=2026-12-07T20:28:11Z released=2026-12-07T20:34:10Z run=none
MACHINE card="NVIDIA L40S" created=2026-12-07T20:34:46Z released=2026-12-07T20:43:16Z run=card1
MACHINE card="NVIDIA H200" created=2026-12-07T20:39:10Z released=2026-12-07T20:59:15Z run=card2
```

## Card 1: NVIDIA L40S

The steps of the run as its log `m16-gpu.log` dates them (UTC):

```
== 2026-12-07T20:38:20Z the bundle
commit: 2cfe47c33eb4c55933c209cadfe62c839e0a1648
== 2026-12-07T20:38:20Z the card
== 2026-12-07T20:38:21Z the CPUs
== 2026-12-07T20:38:21Z the build
== 2026-12-07T20:38:37Z bench info, check
== 2026-12-07T20:38:39Z bench time
== 2026-12-07T20:38:46Z SP1's smallest compressed proof (Q28), through the scripts of milestone M5
M16 GPU DONE (2026-12-07T20:42:40Z)
```

The machine's `card.txt`, `cpus.txt` and `build.txt`, then the output of `bench info`, `bench check` and
`bench time` as `scripts/m16-gpu.sh` saved them, each beginning with the device's line:

```
name, compute_cap, memory.total [MiB], driver_version, clocks.max.sm [MHz], clocks.max.memory [MHz], power.limit [W], pcie.link.gen.max, pcie.link.width.max
NVIDIA L40S, 8.9, 46068 MiB, 610.57.04, 2520 MHz, 9001 MHz, 350.00 W, 4, 16
CPUS n=15 list=0,1,2,3,4,5,6,7,8,9,10,11,12,13,14 allowed=128 model="Intel(R) Xeon(R) Gold 6430"
Cuda compilation tools, release 12.9, V12.9.86
Build cuda_12.9.r12.9/compiler.36037853_0
BUILD nvcc -O3 -std=c++17 -arch=sm_89 -Icrates/tensor-gpu/include crates/tensor-gpu/cuda/bench.cu -lcublas -o out/m16/bench
BENCH sha256=6824f74b650bbc3e509b85e32a4ceb78227b97d8fb388cc3ccfb2937ce2558e5 bytes=2322984 build_s=16
RESULT device name="NVIDIA L40S" cc=8.9 sms=142 clock_khz=2520000 memory_bytes=47695921152 memory_clock_khz=9001000 bus_bits=384 l2_bytes=100663296 runtime=12090 driver=13030
RESULT device name="NVIDIA L40S" cc=8.9 sms=142 clock_khz=2520000 memory_bytes=47695921152 memory_clock_khz=9001000 bus_bits=384 l2_bytes=100663296 runtime=12090 driver=13030
CHECK encode ok h=1
CHECK encode ok h=3
CHECK encode ok h=10
CHECK encode ok h=11
CHECK encode ok h=12
CHECK encode ok h=20
CHECK row_tree_standin ok cols=13 h=9
CHECK row_tree_standin ok cols=210 h=6
CHECK row_tree_standin ok cols=15 h=5
CHECK row_tree_shape ok cols=210 h=8
CHECK zero_check ok n=14
CHECK gkr ok k=10
CHECK batching ok n=12
CHECK opening_standin ok h=10
CHECK opening_shape ok h=10
CHECK combine ok cols=13
CHECK op_gl_add ok
CHECK op_gl_mul ok
CHECK op_ext_add ok
CHECK op_ext_mul ok
CHECK op_ext_base_mul ok
CHECK op_butterfly ok
CHECK op_sha256_block ok
CHECK op_poseidon2_shape ok
CHECK cells ok
CHECK gemm_i8 ok m=64 k=96 n=200 pieces=1 values=any
CHECK gemm_i8 ok m=1024 k=768 n=3072 pieces=1 values=any
CHECK gemm_i8 ok m=64 k=3072 n=96 pieces=1 values=large
CHECK gemm_i8 ok m=16 k=64 n=70016 pieces=2 values=any
CHECKS PASSED: 0 failed
RESULT device name="NVIDIA L40S" cc=8.9 sms=142 clock_khz=2520000 memory_bytes=47695921152 memory_clock_khz=9001000 bus_bits=384 l2_bytes=100663296 runtime=12090 driver=13030
RESULT op=gl_add seconds=0.013678592 min=0.013536256 reps=5 ops=38117834752 per_second=2.786678e+12 threads=581632 iters=16384
RESULT op=gl_mul seconds=0.011611136 min=0.011510784 reps=5 ops=9529458688 per_second=8.207171e+11 threads=581632 iters=4096
RESULT op=ext_add seconds=0.014296064 min=0.014295040 reps=5 ops=38117834752 per_second=2.666317e+12 threads=581632 iters=16384
RESULT op=ext_mul seconds=0.057863167 min=0.057730049 reps=5 ops=9529458688 per_second=1.646895e+11 threads=581632 iters=4096
RESULT op=ext_base_mul seconds=0.047435776 min=0.047430656 reps=5 ops=38117834752 per_second=8.035672e+11 threads=581632 iters=16384
RESULT op=butterfly seconds=0.020297728 min=0.020050943 reps=5 ops=9529458688 per_second=4.694840e+11 threads=581632 iters=4096
RESULT op=sha256_block seconds=0.008770560 min=0.008655872 reps=5 ops=148897792 per_second=1.697700e+10 threads=581632 iters=256
RESULT op=poseidon2_shape seconds=0.013323264 min=0.013323264 reps=5 ops=37224448 per_second=2.793944e+09 threads=581632 iters=64
RESULT copy seconds=0.006286336 min=0.006266880 reps=5 bytes=4294967296 per_second=6.832227e+11
RESULT pass=twiddles logn=25 seconds=0.001796096 min=0.001796096 reps=5 entries=33554431
RESULT pass=encode h=24 seconds=0.006366208 min=0.006363136 reps=5 elements=16777216
RESULT pass=sha_block seconds=0.005902336 min=0.005899264 reps=5 rows=33554432
RESULT pass=sha_final seconds=0.004117504 min=0.004112384 reps=5 rows=33554432 remainder=2
RESULT pass=leaves seconds=0.023832577 min=0.022034431 reps=5 rows=33554432
RESULT pass=tree seconds=0.012750624 min=0.012637600 reps=5 leaves=33554432
RESULT pass=zero_check log_t=12 seconds=0.098795517 min=0.096884735 reps=5 points=16777216
RESULT pass=gkr k=24 seconds=0.021320704 min=0.021294081 reps=5 leaves=16777216
RESULT pass=batching n=24 seconds=0.004558848 min=0.004532224 reps=5 elements=16777216
RESULT pass=combine cols=8 seconds=0.003683328 min=0.003670016 reps=5 positions=33554432
RESULT pass=opening h=24 seconds=0.031741953 min=0.031717377 reps=5 codeword=33554432
RESULT pass=cells seconds=0.001622016 min=0.001610752 reps=5 cells=268435456
RESULT pass=gemm_i8 seconds=0.000024576 min=0.000024576 reps=5 model=gpt2 m=1024 k=768 n=3072 n_run=3072 pieces=1 macs=2415919104 per_second=9.830400e+13 values=large exact=yes
RESULT pass=gemm_i8 seconds=0.000020480 min=0.000020480 reps=5 model=gpt2 m=1024 k=3072 n=768 n_run=768 pieces=1 macs=2415919104 per_second=1.179648e+14 values=large exact=yes
RESULT pass=gemm_i8 seconds=0.000394240 min=0.000391136 reps=5 model=gpt2 m=1024 k=768 n=50257 n_run=50272 pieces=1 macs=39535509504 per_second=1.002828e+14 values=large exact=yes
RESULT pass=gemm_i8 seconds=0.000018432 min=0.000018432 reps=5 model=gemma3 m=1024 k=640 n=2048 n_run=2048 pieces=1 macs=1342177280 per_second=7.281778e+13 values=large exact=yes
RESULT pass=gemm_i8 seconds=0.000016384 min=0.000016384 reps=5 model=gemma3 m=1024 k=2048 n=640 n_run=640 pieces=1 macs=1342177280 per_second=8.192000e+13 values=large exact=yes
RESULT pass=gemm_i8 seconds=0.001942528 min=0.001941472 reps=5 model=gemma3 m=1024 k=640 n=262144 n_run=262144 pieces=4 macs=171798691840 per_second=8.844078e+13 values=large exact=yes
TIME exit=0 wall_s=7
```

The lines of M5's set-up and of SP1's smallest compressed proof that `scripts/m16-gpu.sh` prints from their logs
(`sp1-setup.log`, `sp1-smallest.log`):

```
rustc 1.99.0 (b940084d7 2026-09-28)
libcudart.so.12: found on the system
sp1-gpu-server --version: 6.10.0
PROGRAM bytes=206464 sha256=7a0edb4884947c4f130abf306d0d6824838587b7113274ca730d7afe5b2b08ae
IDENTICAL: the program and its verifying key, computed on this machine, are the recorded ones
PROGRAM bytes=223344 sha256=452ebb60747c0d6c26af8822b7df122c86e9073560834ae8d6f6898621e420db
IDENTICAL: the second program and its verifying key, computed on this machine, are the recorded ones
SET UP. Next: scripts/m5-gpu-run.sh
RUN proof=smallest label=q28 cpus=15 cpu_list=0,1,2,3,4,5,6,7,8,9,10,11,12,13,14 cpus_allowed=128 cpu_quota=30.72
AFFINITY proof=smallest prove=0-14 gpu_server=0-14
RESULT prove prover=cuda kind=compressed mode=checked prompt=4 reply=5 weights_bytes=5944 hints_bytes=8144 cycles=not-counted gas=not-counted client_s=0.997 setup_s=13.950 prove_s=1.788 sp1_verify_s=0.056 peak_rss_bytes=40570880 gpu_server_peak_rss_bytes=12474019840 proof_bytes=1272703 public_values_bytes=134 vkey=0x00367bc866312a25d0d138a577695815130880f4ba811b03f1c12ae7b6dada82 requests=1
VERIFIED
CONTAINER proof=smallest samples=3 mean_cpus=1.11 periods=154 throttled_periods=0 throttled_s=0.000
GPU RUN DONE: 1 proof(s) made and verified, 21 s
```

## Card 2: NVIDIA H200

The steps of the run as its log `m16-gpu.log` dates them (UTC):

```
== 2026-12-07T20:53:45Z the bundle
commit: 2cfe47c33eb4c55933c209cadfe62c839e0a1648
== 2026-12-07T20:53:45Z the card
== 2026-12-07T20:53:46Z the CPUs
== 2026-12-07T20:53:47Z the build
== 2026-12-07T20:54:06Z bench info, check
== 2026-12-07T20:54:09Z bench time
== 2026-12-07T20:54:17Z SP1's smallest compressed proof (Q28), through the scripts of milestone M5
M16 GPU DONE (2026-12-07T20:58:30Z)
```

The machine's `card.txt`, `cpus.txt` and `build.txt`, then the output of `bench info`, `bench check` and
`bench time` as `scripts/m16-gpu.sh` saved them, each beginning with the device's line:

```
name, compute_cap, memory.total [MiB], driver_version, clocks.max.sm [MHz], clocks.max.memory [MHz], power.limit [W], pcie.link.gen.max, pcie.link.width.max
NVIDIA H200, 9.0, 143771 MiB, 595.112.07, 1980 MHz, 3201 MHz, 700.00 W, 5, 16
CPUS n=15 list=0,1,2,3,4,5,6,7,8,9,10,11,12,13,14 allowed=224 model="INTEL(R) XEON(R) PLATINUM 8570"
Cuda compilation tools, release 12.9, V12.9.86
Build cuda_12.9.r12.9/compiler.36037853_0
BUILD nvcc -O3 -std=c++17 -arch=sm_90 -Icrates/tensor-gpu/include crates/tensor-gpu/cuda/bench.cu -lcublas -o out/m16/bench
BENCH sha256=18d0564035b8033fdb8180cfec20a1d1d8fcb5321e1fe61b93927bae4f15ea28 bytes=2339368 build_s=19
RESULT device name="NVIDIA H200" cc=9.0 sms=132 clock_khz=1980000 memory_bytes=150111977472 memory_clock_khz=3201000 bus_bits=6016 l2_bytes=62914560 runtime=12090 driver=13020
RESULT device name="NVIDIA H200" cc=9.0 sms=132 clock_khz=1980000 memory_bytes=150111977472 memory_clock_khz=3201000 bus_bits=6016 l2_bytes=62914560 runtime=12090 driver=13020
CHECK encode ok h=1
CHECK encode ok h=3
CHECK encode ok h=10
CHECK encode ok h=11
CHECK encode ok h=12
CHECK encode ok h=20
CHECK row_tree_standin ok cols=13 h=9
CHECK row_tree_standin ok cols=210 h=6
CHECK row_tree_standin ok cols=15 h=5
CHECK row_tree_shape ok cols=210 h=8
CHECK zero_check ok n=14
CHECK gkr ok k=10
CHECK batching ok n=12
CHECK opening_standin ok h=10
CHECK opening_shape ok h=10
CHECK combine ok cols=13
CHECK op_gl_add ok
CHECK op_gl_mul ok
CHECK op_ext_add ok
CHECK op_ext_mul ok
CHECK op_ext_base_mul ok
CHECK op_butterfly ok
CHECK op_sha256_block ok
CHECK op_poseidon2_shape ok
CHECK cells ok
CHECK gemm_i8 ok m=64 k=96 n=200 pieces=1 values=any
CHECK gemm_i8 ok m=1024 k=768 n=3072 pieces=1 values=any
CHECK gemm_i8 ok m=64 k=3072 n=96 pieces=1 values=large
CHECK gemm_i8 ok m=16 k=64 n=70016 pieces=2 values=any
CHECKS PASSED: 0 failed
RESULT device name="NVIDIA H200" cc=9.0 sms=132 clock_khz=1980000 memory_bytes=150111977472 memory_clock_khz=3201000 bus_bits=6016 l2_bytes=62914560 runtime=12090 driver=13020
RESULT op=gl_add seconds=0.017366144 min=0.017365664 reps=5 ops=35433480192 per_second=2.040377e+12 threads=540672 iters=16384
RESULT op=gl_mul seconds=0.013560992 min=0.013557728 reps=5 ops=8858370048 per_second=6.532243e+11 threads=540672 iters=4096
RESULT op=ext_add seconds=0.017362368 min=0.017362017 reps=5 ops=35433480192 per_second=2.040821e+12 threads=540672 iters=16384
RESULT op=ext_mul seconds=0.064668129 min=0.064664192 reps=5 ops=8858370048 per_second=1.369820e+11 threads=540672 iters=4096
RESULT op=ext_base_mul seconds=0.054062271 min=0.054060863 reps=5 ops=35433480192 per_second=6.554197e+11 threads=540672 iters=16384
RESULT op=butterfly seconds=0.022481279 min=0.022463776 reps=5 ops=8858370048 per_second=3.940332e+11 threads=540672 iters=4096
RESULT op=sha256_block seconds=0.009951808 min=0.009951296 reps=5 ops=138412032 per_second=1.390823e+10 threads=540672 iters=256
RESULT op=poseidon2_shape seconds=0.013918976 min=0.013918240 reps=5 ops=34603008 per_second=2.486031e+09 threads=540672 iters=64
RESULT copy seconds=0.001155904 min=0.001119136 reps=5 bytes=4294967296 per_second=3.715678e+12
RESULT pass=twiddles logn=25 seconds=0.002319072 min=0.002318496 reps=5 entries=33554431
RESULT pass=encode h=24 seconds=0.002894816 min=0.002891872 reps=5 elements=16777216
RESULT pass=sha_block seconds=0.002883584 min=0.002882912 reps=5 rows=33554432
RESULT pass=sha_final seconds=0.002843968 min=0.002843424 reps=5 rows=33554432 remainder=2
RESULT pass=leaves seconds=0.027064384 min=0.027061312 reps=5 rows=33554432
RESULT pass=tree seconds=0.013685600 min=0.013683648 reps=5 leaves=33554432
RESULT pass=zero_check log_t=12 seconds=0.104734116 min=0.104236130 reps=5 points=16777216
RESULT pass=gkr k=24 seconds=0.017607616 min=0.017580383 reps=5 leaves=16777216
RESULT pass=batching n=24 seconds=0.001808544 min=0.001800704 reps=5 elements=16777216
RESULT pass=combine cols=8 seconds=0.001272576 min=0.001271104 reps=5 positions=33554432
RESULT pass=opening h=24 seconds=0.031487553 min=0.031437248 reps=5 codeword=33554432
RESULT pass=cells seconds=0.000286560 min=0.000286048 reps=5 cells=268435456
RESULT pass=gemm_i8 seconds=0.000019680 min=0.000019360 reps=5 model=gpt2 m=1024 k=768 n=3072 n_run=3072 pieces=1 macs=2415919104 per_second=1.227601e+14 values=large exact=yes
RESULT pass=gemm_i8 seconds=0.000023456 min=0.000022720 reps=5 model=gpt2 m=1024 k=3072 n=768 n_run=768 pieces=1 macs=2415919104 per_second=1.029979e+14 values=large exact=yes
RESULT pass=gemm_i8 seconds=0.000110112 min=0.000108608 reps=5 model=gpt2 m=1024 k=768 n=50257 n_run=50272 pieces=1 macs=39535509504 per_second=3.590482e+14 values=large exact=yes
RESULT pass=gemm_i8 seconds=0.000016256 min=0.000015360 reps=5 model=gemma3 m=1024 k=640 n=2048 n_run=2048 pieces=1 macs=1342177280 per_second=8.256504e+13 values=large exact=yes
RESULT pass=gemm_i8 seconds=0.000022144 min=0.000021920 reps=5 model=gemma3 m=1024 k=2048 n=640 n_run=640 pieces=1 macs=1342177280 per_second=6.061133e+13 values=large exact=yes
RESULT pass=gemm_i8 seconds=0.000465184 min=0.000461664 reps=5 model=gemma3 m=1024 k=640 n=262144 n_run=262144 pieces=4 macs=171798691840 per_second=3.693134e+14 values=large exact=yes
TIME exit=0 wall_s=8
```

The lines of M5's set-up and of SP1's smallest compressed proof that `scripts/m16-gpu.sh` prints from their logs
(`sp1-setup.log`, `sp1-smallest.log`):

```
rustc 1.99.0 (b940084d7 2026-09-28)
libcudart.so.12: found on the system
sp1-gpu-server --version: 6.10.0
PROGRAM bytes=206464 sha256=7a0edb4884947c4f130abf306d0d6824838587b7113274ca730d7afe5b2b08ae
IDENTICAL: the program and its verifying key, computed on this machine, are the recorded ones
PROGRAM bytes=223344 sha256=452ebb60747c0d6c26af8822b7df122c86e9073560834ae8d6f6898621e420db
IDENTICAL: the second program and its verifying key, computed on this machine, are the recorded ones
SET UP. Next: scripts/m5-gpu-run.sh
RUN proof=smallest label=q28 cpus=15 cpu_list=0,1,2,3,4,5,6,7,8,9,10,11,12,13,14 cpus_allowed=224 cpu_quota=26.88
AFFINITY proof=smallest prove=0-14 gpu_server=0-14
RESULT prove prover=cuda kind=compressed mode=checked prompt=4 reply=5 weights_bytes=5944 hints_bytes=8144 cycles=not-counted gas=not-counted client_s=1.681 setup_s=16.287 prove_s=2.669 sp1_verify_s=0.097 peak_rss_bytes=40198144 gpu_server_peak_rss_bytes=12576305152 proof_bytes=1272703 public_values_bytes=134 vkey=0x00367bc866312a25d0d138a577695815130880f4ba811b03f1c12ae7b6dada82 requests=1
VERIFIED
CONTAINER proof=smallest samples=4 mean_cpus=1.36 periods=205 throttled_periods=0 throttled_s=0.000
GPU RUN DONE: 1 proof(s) made and verified, 28 s
```

## The projection

```
$ python3 -I model/m16_cards.py
== the full request's counts of the units the bench times (derived by model/stage4_b.py)
   GPT-2 124M: 232,816,115,712 multiply-accumulates of bytes in the forward pass; 3,506,852,864 cells; 3,523,215,360 elements committed of the request and 134,217,728 of the weights; 33,554,432 rows of 27 blocks of SHA-256; 3,279,537,152 leaves of lookup arguments; columns of 16,777,216 and 16,777,216; 8,256,200,512 multiply-accumulates of bytes in the matrix-product sumchecks
   Gemma 3 270M: 415,844,270,080 multiply-accumulates of bytes in the forward pass; 5,482,921,984 cells; 5,486,149,632 elements committed of the request and 285,212,672 of the weights; 33,554,432 rows of 42 blocks of SHA-256; 5,418,816,516 leaves of lookup arguments; columns of 16,777,216 and 16,777,216; 14,493,938,480 multiply-accumulates of bytes in the matrix-product sumchecks
   a cell of the zero-check: 0.075254 points of the slice's (derived from M15's record)
== NVIDIA L40S (card of the record: NVIDIA L40S), compute capability 8.9, 142 multiprocessors; the bench's 29 checks passed on it
   unit times (measured, the median of the runs over the size): encode 0.3795 ns; sha_block 0.1759 ns; sha_final 0.1227 ns; leaf 0.7103 ns; node 0.38 ns; zero_point 5.889 ns; gkr_leaf 1.271 ns; batching 0.2717 ns; combine 0.01372 ns; opening 1.892 ns; cell 0.006042 ns
   the control: SP1's smallest proof took 1.788 s on this machine, 1.113 times the 1.606 s of M12's third machine, whose serving time the multiples divide by (both measured; the multiples are not changed by it)
-- GPT-2 124M on this L40S: serving 0.026460 GPU-seconds a reply (measured, M12's third machine)
   the 8-bit product: 98.30 x 10^12 multiply-accumulates a second, the lowest of the model's three shapes (measured, exact)
      the forward pass and its cells                 5.773 s (37.1 %) (measured units 0.024 s, not timed 5.750 s at the serving run's share)
      the commitment: encoding                       1.337 s ( 8.6 %)
      the commitment: hashing                        0.194 s ( 1.2 %)
      zero-checks                                    1.554 s (10.0 %)
      lookup arguments                               4.168 s (26.8 %)
      matrix-product sumchecks                       0.000 s ( 0.0 %)
      batching, and the openings                     2.545 s (16.3 %)
   the tensor proof 15.57 s; SP1's own part 13.99 s (the smallest proof measured on this L40S, 1.788 s; the verifier's gas at M12's rate 12.20 s, projected, with one instance an argument, a tree over all its leaves, as section 3 counts the arguments); in all 29.56 s, 1,117 times serving (projected)
      with the slice's form all through, every side padded and an instance for each lookup column of each domain: 1.71 times the cells, the tensor proof taken as that many times its time; SP1's own part 21.90 s, 1,834 times serving (projected)
      with the slice's verifier on the design's boxes, an instance for each lookup column of each box: SP1's own part 43.92 s, 2,248 times serving (projected)
-- Gemma 3 270M on this L40S: serving 0.039085 GPU-seconds a reply (measured, M12's third machine)
   the 8-bit product: 72.82 x 10^12 multiply-accumulates a second, the lowest of the model's three shapes (measured, exact)
      the forward pass and its cells                 7.564 s (32.6 %) (measured units 0.039 s, not timed 7.525 s at the serving run's share)
      the commitment: encoding                       2.082 s ( 9.0 %)
      the commitment: hashing                        0.283 s ( 1.2 %)
      zero-checks                                    2.430 s (10.5 %)
      lookup arguments                               6.886 s (29.7 %)
      matrix-product sumchecks                       0.000 s ( 0.0 %)
      batching, and the openings                     3.951 s (17.0 %)
   the tensor proof 23.20 s; SP1's own part 17.73 s (the smallest proof measured on this L40S, 1.788 s; the verifier's gas at M12's rate 15.94 s, projected, with one instance an argument, a tree over all its leaves, as section 3 counts the arguments); in all 40.92 s, 1,047 times serving (projected)
      with the slice's form all through, every side padded and an instance for each lookup column of each domain: 1.23 times the cells, the tensor proof taken as that many times its time; SP1's own part 37.27 s, 1,681 times serving (projected)
      with the slice's verifier on the design's boxes, an instance for each lookup column of each box: SP1's own part 54.40 s, 1,985 times serving (projected)
== NVIDIA H200 (card of the record: NVIDIA H200), compute capability 9.0, 132 multiprocessors; the bench's 29 checks passed on it
   unit times (measured, the median of the runs over the size): encode 0.1725 ns; sha_block 0.08594 ns; sha_final 0.08476 ns; leaf 0.8066 ns; node 0.4079 ns; zero_point 6.243 ns; gkr_leaf 1.049 ns; batching 0.1078 ns; combine 0.004741 ns; opening 1.877 ns; cell 0.001068 ns
   no control: the serving time is the benchmark's (asserted), of a machine this project did not run; nothing sets this H200 beside it
-- GPT-2 124M on this H200: serving 0.010218 GPU-seconds a reply (asserted: the inference-proofs benchmark, release v1.0, 4 Dec 2026; not reproduced)
   the 8-bit product: 103.00 x 10^12 multiply-accumulates a second, the lowest of the model's three shapes (measured, exact)
      the forward pass and its cells                 6.400 s (48.0 %) (measured units 0.006 s, not timed 6.394 s at the serving run's share)
      the commitment: encoding                       0.608 s ( 4.6 %)
      the commitment: hashing                        0.119 s ( 0.9 %)
      zero-checks                                    1.647 s (12.4 %)
      lookup arguments                               3.442 s (25.8 %)
      matrix-product sumchecks                       0.000 s ( 0.0 %)
      batching, and the openings                     1.117 s ( 8.4 %)
   the tensor proof 13.33 s; SP1's own part 14.87 s (the smallest proof measured on this H200, 2.669 s; the verifier's gas at M12's rate 12.20 s, projected, with one instance an argument, a tree over all its leaves, as section 3 counts the arguments); in all 28.20 s, 2,760 times serving (projected)
      with the slice's form all through, every side padded and an instance for each lookup column of each domain: 1.71 times the cells, the tensor proof taken as that many times its time; SP1's own part 22.78 s, 4,461 times serving (projected)
      with the slice's verifier on the design's boxes, an instance for each lookup column of each box: SP1's own part 44.80 s, 5,689 times serving (projected)
== B's stop rule (D-025), GPT-2 124M over 20,000 times serving on every card timed: not met (the L40S 1,117 times; the H200 2,760 times)
== GPU-hours (derived from the record's MACHINE lines: each machine from its creation to its release, as the laptop's clock read them; not a billed figure): NVIDIA L40S 0.100 (no run used); NVIDIA L40S 0.142 (card1); NVIDIA H200 0.335 (card2); in all 0.576, of the cap of 2
```

## Item 13's exit test

Each timing with its command, on one L40S and one H200, each with the run bound to 15 CPUs: the exact 8-bit integer
product at the layer shapes of both models, the largest among them (`pass=gemm_i8`, `exact=yes`); a commitment pass
(`encode`, `sha_block`, `sha_final`, `leaves`, `tree`); a sumcheck pass (`zero_check`, `gkr`); and SP1's smallest
compressed proof on both cards, on the H200 for Q28 and on the L40S as the control. From them, by
`model/m16_cards.py`, the projected time of GPT-2 124M's full request on each card and its multiple of serving, with
the control and the form of the lookup arguments beside it. The exit test is met. B's stop rule is not met. Item
14's exit test, stop rule and cap are set next ([`plan/ROADMAP.md`](../../plan/ROADMAP.md)).
