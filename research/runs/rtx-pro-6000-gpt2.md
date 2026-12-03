# GPT-2 124M on one NVIDIA RTX PRO 6000 Blackwell Server Edition: the control, and the gate

**State, 3 Dec 2026: stopped at the gate, as planned. One NVIDIA RTX PRO 6000 Blackwell Server Edition, on one rented
machine, proved the control of GPT-2 124M in 457.089 s; machine 3 of milestone M12, one NVIDIA L40S, took 423.634 s:
machine 3's time over this one's is 0.927 (derived).** The gate had been set before the rental at 368 s, machine 3's
time over 1.15. The control took longer, so the machine's script stopped before the full request of 512 + 512 tokens.
No full request and no serving run were made on this card: there is no multiple of serving cost for it.

The question was whether this card proves GPT-2 124M's full request faster than an L40S, and whether GPT-2 124M's
multiple of serving cost goes down on it. The baseline is machine 3 of `research/runs/M12-full-requests.md`, which made
the release's proof of GPT-2 124M. Everything was as there: `scripts/m12-gpu-all.sh` with `--released-only
--skip-batch --skip-executor --skip-new-short`, the same two programs, the settings R5
(`SP1_WORKER_NUM_CORE_WORKERS=8`, `SP1_WORKER_USE_FIXED_PK=true`, `SP1_WORKER_VERIFY_INTERMEDIATES=false`) and SP1
6.10.0's released GPU server. One option is new: `--gpt2-only` leaves out every step of the second model.

No security claim is made for anything in this record. `specs/SPEC-0002-checked-matmul.md` is a draft that nobody has
reviewed; a refused proof shows that one change was refused, and nothing about changes that were not tried.

Every number below is measured, with its output in this record, or derived by `python3 -I model/rtx_pro_6000.py`
(section "The figures derived"), or called a projection. One proof was made of each run: a ratio between two machines
is of two proofs.

## What the run measured

| | This machine | Machine 3 of M12 | Grade |
|---|---|---|---|
| The card | RTX PRO 6000 Blackwell Server Edition, 97,887 MiB | L40S, 49,140 MiB | measured (`nvidia-smi`) |
| Its compute capability | 12.0 | 8.9 | asserted: NVIDIA's list, https://developer.nvidia.com/cuda/gpus (read 3 Dec 2026), "Data Center" for both |
| The driver | 580.173.02 | 595.91.07 | measured |
| CPUs online; the container's quota | 288 (Xeon 6960P); 34.56 CPUs | 128 (Xeon Gold 6438M); 40.96 CPUs | measured |
| The smallest proof, a synthetic model | 2.585 s | 1.606 s | measured |
| **The control: GPT-2 124M, 16 + 16 tokens, the program before M12** | **457.089 s** | **423.634 s** | measured, one proof each |
| Machine 3's time over this machine's | **0.927** | | derived |
| Seconds per 10^9 PGU of the control | 105.150 | 97.454 | derived |
| The GPU permit held for 621 core shards | 218.8 s | 267.3 s | measured (the server's lines, summed) |
| The same for 621 normalize proofs; 207 compress proofs | 190.5 s; 37.8 s | 124.7 s; 26.0 s | measured (the same) |
| CPUs the container used on average during the control; periods its quota held it back | 21.77; 627 of 4,717 | 14.85; 24 of 4,318 | measured (samples) |
| The full request, 512 + 512 tokens | not made: the gate | 2,466.357 s | measured |
| The multiple of serving cost, the full request | none: no full request and no serving run | 9.32 x 10^4 | derived |
| GPU-hours billed for the rented machine | 0.347 | | measured (the rental's invoice) |

What this shows, and what it does not:

- **SP1 6.10.0's released GPU server runs on compute capability 12.0.** Both proofs were made and verified on the
  machine. The control was verified on the laptop as well, with its ten changed copies refused, and the verifier of
  this checkout refused it for its program, as it must (section "Both proofs verified on the laptop";
  `research/evidence/sp1-findings.md`, H19).
- **On this machine the control took longer than on machine 3**: 0.927 times machine 3's speed. The two proofs had the
  same 594 shards, range for range, and the same 1,451 permits of the GPU server, held 98.0 % and 98.8 % of the time.
- **The card did the core shards faster and the recursion proofs more slowly.** The permit for the 621 core shards was
  held 218.8 s here and 267.3 s on machine 3 (machine 3's over this machine's: 1.222); for the 621 normalize proofs
  190.5 s against 124.7 s (0.655), of which 83.6 s against 48.4 s came before `Proving shard`, while the shard's
  traces reach the card (H15); for the 207 compress proofs 37.8 s against 26.0 s (0.688).
- **This machine's container was held back by its quota more often**: in 627 of 4,717 periods, against 24 of 4,318;
  it used 21.77 CPUs on average against 14.85. Whether more CPUs would have made the recursion proofs as fast as on
  machine 3 is not established.
- **Projected, not measured:** if every part of a proof gained what the control's core shards gained here, and none
  more, a proof would take machine 3's time over 1.222: the control 347 s and the full request 2,019 s. That
  assumes the full request's parts behave as the control's did, which was not measured on this card.
- **One machine of each card.** Machines with one card differed by up to 1.33 times on the control
  (`research/runs/M12-full-requests.md`), and these two differ in more than the card: the CPUs, the quota, the
  driver and the kernel (5.15 here, 6.8 there). The run places this machine, not the card.
- **Not made on this card**: the full request, the serving run, and so the multiple; the second model; batches; the
  patched GPU server.

## How it was run

- The bundle: `scripts/m12-bundle.sh --baseline FOLDER --gpt2-only` at commit `e501a7d` of branch
  `rtx-pro-gpt2-2026-12-03`, in a clone outside this checkout: 14 files, 147,578,880 bytes, SHA-256
  `0924438de58bef584caa991dbadeb1c0b138879d87ea62d7bf8a5699d6a21793`. The two guest programs of the baseline commit
  `69d6616` were built again on the laptop and had the recorded SHA-256 (`c6460347...` and `186a2761...`, as the
  machine's log shows); the weights file of GPT-2 124M had the recorded commitment. The prover gas in the bundle's
  `gas.lines`, which the machine's script uses only for its estimates against the cap, is that of the executor runs
  in `research/runs/M12-exit-test.md`, the same program, and was not measured again.
- On the machine, a container of the image `nvidia/cuda:12.9.1-devel-ubuntu24.04` with 150 GB of disk, in the
  bundle's folder:
  `M12_CAP_SECONDS=5400 bash m12-gpu-all.sh --cap-hours 2 --released-only --skip-batch --skip-executor
  --skip-new-short --gpt2-only --min-cpus 32 --gate-control 368`. The gate is machine 3's control, 423.634 s, over
  1.15, set before the rental: a card that does not prove the control at least 1.15 times as fast as machine 3 was
  not to be given the full request.
- The laptop copied the machine's archive of results after each step and gave the machine back when its log ended.
  Nothing of the rental but its GPU-hours is in this record (D-014).

## How to read it

- Lines starting with `$` are commands, typed at the root of the repository; what follows is their output, with the
  laptop's paths replaced (`scrub` in `scripts/env.sh`). In the machine's log, `BASELINE` stands for the checkout of
  the baseline commit on the machine, and paths without a folder before `out/` are in the checkout of the bundle's
  commit.
- The script's lines name "the programs of M9 and M10" for the control: the programs before M12, of which only GPT-2
  124M's was proved here.

## The machine and its set-up

The first lines of the machine's log, `results/m12-all.log` in its archive: the card, the CPUs and the container's
quota (microseconds of CPU time per period, and the period), the two checkouts with their programs built again and
held to the recorded files, and the hints held to the laptop's lines. The patched GPU server was not built
(`--released-only`).

```
M12 part B, 2026-12-03T12:33:12Z; the cap: 5400 s; the models: gpt2
NVIDIA RTX PRO 6000 Blackwell Server Edition, 97887 MiB, 580.173.02
machine: 288 CPUs online; the quota of the container: 3456000 100000
CPU(s):                                  288
Model name:                              Intel(R) Xeon(R) 6960P
Thread(s) per core:                      2
Core(s) per socket:                      72
Socket(s):                               2
CPU(s) scaling MHz:                      22%
NUMA node(s):                            6
MemTotal:       1056440084 kB
MemAvailable:   907978452 kB
memory.max of the container: 367172517888
/dev/shm: 65011712 KiB
Linux 5.15.0-187-generic x86_64
the container may use 34.56 CPUs; asked for: at least 32
== 2026-12-03T12:33:13Z set-up: the checkout of milestone M12
the bundle's files have their SHA-256 (14 files)
commit of M12: e501a7dcba105ab9b69ff8fc12c06b19536f5815; baseline commit: 69d6616ee1dc97ba6e3f56a92dd45eb7362d6438
rustc 1.99.0 (b940084d7 2026-09-28)
sp1-gpu-server --version: 6.10.0
PROGRAM bytes=206464 sha256=7a0edb4884947c4f130abf306d0d6824838587b7113274ca730d7afe5b2b08ae
IDENTICAL: the program and its verifying key, computed on this machine, are the recorded ones
PROGRAM bytes=223344 sha256=452ebb60747c0d6c26af8822b7df122c86e9073560834ae8d6f6898621e420db
IDENTICAL: the second program and its verifying key, computed on this machine, are the recorded ones
SET UP. Next: scripts/m5-gpu-run.sh
the released GPU server: 263979648 bytes, sha256 4043fe250c471515e144f4ae722b7ea3afd9bdc257609d3bcd9fea6247f74537
DONE setup-new
== 2026-12-03T12:36:09Z set-up: the baseline checkout and the patched GPU server, side by side
PROGRAM bytes=202456 sha256=c64603471a2f996f8e8e6346e4a3ed94b9b4cde67b4e90ee42d1547705494a5c
IDENTICAL: the program and its verifying key, computed on this machine, are the recorded ones
PROGRAM bytes=218040 sha256=186a2761088478185817a846cc39c687b6b23c17bfcc4ddb66506af92a96ff63
IDENTICAL: the second program and its verifying key, computed on this machine, are the recorded ones
SET UP. Next: scripts/m5-gpu-run.sh
DONE setup-old
    Finished `release` profile [optimized] target(s) in 7.32s
    Finished `release` profile [optimized] target(s) in 6.86s
intgpt2 witness: 9 positions, 34 threads, 0.00 s (weights file read before the clock started; writing BASELINE/out/m12/gpt2/requests/smallest.hints.bin included)
intgpt2 witness: 9 positions, 34 threads, 0.00 s (weights file read before the clock started; writing out/m12/gpt2/requests/smallest.hints.bin included)
IDENTICAL: the hints made here are those of the laptop's lines, for every run
DONE hints
the patched GPU server was not built: item 1's runs are left out
DONE server-not-built
```

## The runs

The rest of the machine's log, in the form of `research/runs/M12-full-requests.md`, section 9: each run starts with a
line `== TIME run LABEL: MODEL REQUEST, the SERVER GPU server (sha256 ...)` and ends with `DONE run LABEL` once its
proof was made and verified on the machine; `RESULT prove` has the proving time (`prove_s`). `model/m12_proofs.py`
reads this section, for `model/rtx_pro_6000.py`. The script prints its last line twice: before and after it packs
its archive.

```
== 2026-12-03T12:39:00Z the smallest proof
== 2026-12-03T12:39:00Z run m12-smallest: gpt2 smallest, the released GPU server (sha256 4043fe250c471515e144f4ae722b7ea3afd9bdc257609d3bcd9fea6247f74537) 
AFFINITY proof=smallest prove=0-287 gpu_server=0-287
CONTAINER proof=smallest samples=3 mean_cpus=1.77 periods=154 throttled_periods=0 throttled_s=0.000
CPU proof=smallest samples=3 mean_cpu_busy_percent=13.8 mean_gpu_server_cpu_percent=139.4 mean_prove_cpu_percent=2.1
GPU RUN DONE: 1 proof(s) made and verified, 21 s
RESULT prove prover=cuda kind=compressed mode=checked prompt=4 reply=5 weights_bytes=5944 hints_bytes=8144 cycles=not-counted gas=not-counted client_s=1.077 setup_s=12.337 prove_s=2.585 sp1_verify_s=0.162 peak_rss_bytes=41656320 gpu_server_peak_rss_bytes=12504657920 proof_bytes=1272703 public_values_bytes=134 vkey=0x00367bc866312a25d0d138a577695815130880f4ba811b03f1c12ae7b6dada82 requests=1
RUN proof=smallest label=m12-smallest cpus=all cpu_list=all cpus_allowed=288 cpu_quota=34.56 env=RUST_LOG=info,sp1_hypercube::prover::permits=debug,sp1_gpu_jagged_tracegen=debug,sp1_gpu_shard_prover=debug,sp1_prover::worker=debug env=SP1_WORKER_VERIFY_INTERMEDIATES=false env=SP1_WORKER_USE_FIXED_PK=true env=SP1_WORKER_NUM_CORE_WORKERS=8
SAMPLES proof=smallest prover=cuda samples=4 gpu_mem_mib=13379 gpu_util_percent=100 gpu_server_rss_kib=12087632 prove_rss_kib=38748
SERVER-ENV proof=smallest RUST_LOG=info,sp1_hypercube::prover::permits=debug,sp1_gpu_jagged_tracegen=debug,sp1_gpu_shard_prover=debug,sp1_prover::worker=debug SP1_WORKER_NUM_CORE_WORKERS=8 SP1_WORKER_USE_FIXED_PK=true SP1_WORKER_VERIFY_INTERMEDIATES=false
VERIFIED
DONE run m12-smallest
== 2026-12-03T12:39:21Z the control (item 4): the programs of M9 and M10, the released server
== 2026-12-03T12:39:21Z run control-gpt2: gpt2 16x16, the released GPU server (sha256 4043fe250c471515e144f4ae722b7ea3afd9bdc257609d3bcd9fea6247f74537) --skip-smallest
AFFINITY proof=16x16 gpu_server_children: sp1-native-runn=0-287
AFFINITY proof=16x16 prove=0-287 gpu_server=0-287
CONTAINER proof=16x16 samples=91 mean_cpus=21.77 periods=4717 throttled_periods=627 throttled_s=142.946
CPU proof=16x16 samples=91 mean_cpu_busy_percent=10.3 mean_gpu_server_cpu_percent=2171.7 mean_prove_cpu_percent=0.5
GPU RUN DONE: 1 proof(s) made and verified, 477 s
RESULT prove prover=cuda kind=compressed mode=checked prompt=16 reply=16 weights_bytes=128057104 hints_bytes=15317056 cycles=not-counted gas=not-counted client_s=1.021 setup_s=12.902 prove_s=457.089 sp1_verify_s=0.144 peak_rss_bytes=455028736 gpu_server_peak_rss_bytes=32691642368 proof_bytes=1272787 public_values_bytes=218 vkey=0x007b46b32debee84d48e2642f29d452132462ef8f89b5af7241da51cacc873b5
RUN proof=16x16 label=control-gpt2 cpus=all cpu_list=all cpus_allowed=288 cpu_quota=34.56 env=RUST_LOG=info,sp1_hypercube::prover::permits=debug,sp1_gpu_jagged_tracegen=debug,sp1_gpu_shard_prover=debug,sp1_prover::worker=debug env=SP1_WORKER_VERIFY_INTERMEDIATES=false env=SP1_WORKER_USE_FIXED_PK=true env=SP1_WORKER_NUM_CORE_WORKERS=8
SAMPLES proof=16x16 prover=cuda samples=92 gpu_mem_mib=27599 gpu_util_percent=97 gpu_server_rss_kib=28786212 prove_rss_kib=303796
SERVER-ENV proof=16x16 RUST_LOG=info,sp1_hypercube::prover::permits=debug,sp1_gpu_jagged_tracegen=debug,sp1_gpu_shard_prover=debug,sp1_prover::worker=debug SP1_WORKER_NUM_CORE_WORKERS=8 SP1_WORKER_USE_FIXED_PK=true SP1_WORKER_VERIFY_INTERMEDIATES=false
VERIFIED
DONE run control-gpt2
GATE: the control of GPT-2 124M took 457.089 s; the gate is 368 s
M12 ALL STOPPED: the control of GPT-2 124M took 457.089 s, more than the 368 s of the gate: nothing more is made on this machine (2026-12-03T12:47:20Z, 848 s)
```

## The proofs of the machine's list

`results/proofs.txt` of the archive: the label of each run, the model, the request, the GPU server, the proof file,
its size in bytes and its SHA-256.

```
m12-smallest gpt2 smallest released work/zkvm-inference/out/m12/gpt2/gpu-smallest-20261203T123900Z.proof 1272703 1341e7efed56eb57c3f6cf4b0c03041da60095ecec7f2f09e13431f4526146fb
control-gpt2 gpt2 16x16 released work/baseline/zkvm-inference/out/m12/gpt2/gpu-16x16-20261203T123922Z.proof 1272787 444c33a4c2bd1f8a2485c0cc341a1f2979fdac34b7fccadac55ba652860459cf
```

## The shards of each proof

`model/m5_proof.py --chunks` on the output of each proving command of the machine. The control has the shards of
machine 3's control, range for range (`research/runs/M12-full-requests.md`, section 10): the same program on the
same request.

```
== the shards of each proof's execution, from the lines `tracing chunk at clk range` of its output (ranges measured; counts, means and shares derived). A band is 2 million units of SP1's clock wide; bands with fewer than 1 % of the shards are left out
  gpu-smallest-20261203T123900Z: 1 shards over 4,895,936 units of the clock, one after the other without a gap; the shortest 4,895,936, the longest 4,895,936
      4 to 6   million:     1 shards, 100.0 % of the clock, mean length 4,895,936
  gpu-16x16-20261203T123922Z: GPT-2 124M, 16 + 16 tokens: 594 shards over 26,772,578,024 units of the clock, one after the other without a gap; the shortest 2,526,024, the longest 64,533,160
    3,188,878,237 cycles (the record of milestone M7, step 3e): 8.396 units of the clock per cycle
     18 to 20  million:    52 shards,   3.6 % of the clock, mean length 18,771,813; 2,235,908 cycles a shard,  180.1 elements of trace per cycle if cut for its area
     22 to 24  million:   154 shards,  13.5 % of the clock, mean length 23,506,677; 2,799,877 cycles a shard,  143.8 elements of trace per cycle if cut for its area
     44 to 46  million:     6 shards,   1.0 % of the clock, mean length 45,081,084; 5,369,602 cycles a shard,   75.0 elements of trace per cycle if cut for its area
     50 to 52  million:    58 shards,  11.2 % of the clock, mean length 51,777,287; 6,167,186 cycles a shard,   65.3 elements of trace per cycle if cut for its area
     52 to 54  million:    22 shards,   4.4 % of the clock, mean length 53,203,837; 6,337,102 cycles a shard,   63.5 elements of trace per cycle if cut for its area
     54 to 56  million:    27 shards,   5.6 % of the clock, mean length 55,475,112; 6,607,633 cycles a shard,   60.9 elements of trace per cycle if cut for its area
     56 to 58  million:    33 shards,   7.0 % of the clock, mean length 56,624,305; 6,744,513 cycles a shard,   59.7 elements of trace per cycle if cut for its area
     58 to 60  million:    24 shards,   5.3 % of the clock, mean length 58,784,576; 7,001,823 cycles a shard,   57.5 elements of trace per cycle if cut for its area
     60 to 62  million:    24 shards,   5.5 % of the clock, mean length 60,951,505; 7,259,926 cycles a shard,   55.5 elements of trace per cycle if cut for its area
     62 to 64  million:    59 shards,  14.1 % of the clock, mean length 63,835,010; 7,603,380 cycles a shard,   53.0 elements of trace per cycle if cut for its area
     64 to 66  million:   106 shards,  25.5 % of the clock, mean length 64,343,102; 7,663,898 cycles a shard,   52.5 elements of trace per cycle if cut for its area
```

## The permit of the GPU server while each proof was made

`model/m5_proof.py --permits` on the same files (`research/evidence/sp1-findings.md`, section H15).

```
== the GPU permit of SP1's server while each proof was made, from its lines at level debug (research/evidence/sp1-findings.md, section H15; times measured, sums and shares derived)
  The server has one permit; a proof holds it from before its shard's traces are on the card until the shard is proved. `Proving shard` is printed once the traces are on the card.
  gpu-smallest-20261203T123900Z: 2.748 s from `Proving with mode` to `Destroying key`; 7 permits released in it, held 1.1 s in all (39.8 %), free 1.7 s
    no two permits overlapped; the shortest time from a release to the next taking 0.124 ms
    a normalize proof: 2 permits, held 0.6 s; before its `Proving shard` 0.3 s of it (49.0 %, over the 2 with such a line)
    a core shard, with the fixed key: 2 permits, held 0.4 s; before its `Proving shard` 0.1 s of it (19.9 %, over the 2 with such a line)
    a compress proof: 1 permits, held 0.1 s; before its `Proving shard` 0.0 s of it (7.6 %, over the 1 with such a line)
    the set-up of a key: 2 permits, held 0.0 s; before its `Proving shard` 0.0 s of it (0.0 %, over the 0 with such a line)
    from taking a permit to its `Proving shard`: 0.4 s in all, median 0.046 s, largest 0.157 s
    the permit free: 0.0 s before the first permit; 0.8 s of the 1.5 s after the last core shard's permit, when only recursion proofs were left; 0.8 s between
    the 1 tasks of a core shard with both permits, each from its `tracing chunk at clk range`: before the core permit 0.4 s in all, median 0.445 s; core permit held 0.2 s in all, median 0.231 s; between the two permits 0.7 s in all, median 0.694 s; normalize permit held 0.3 s in all, median 0.294 s; 0.61 tasks in flight on average
    samples inside that time: 1, with the GPU at 0 % in 1; at those moments the permit was held, before its `Proving shard` in 1; held, after its `Proving shard` in 0; free in 0
  gpu-16x16-20261203T123922Z: 456.411 s from `Proving with mode` to `Destroying key`; 1,451 permits released in it, held 447.1 s in all (98.0 %), free 9.3 s
    no two permits overlapped; the shortest time from a release to the next taking 0.065 ms
    a core shard, with the fixed key: 621 permits, held 218.8 s; before its `Proving shard` 12.9 s of it (5.9 %, over the 621 with such a line)
    a normalize proof: 621 permits, held 190.5 s; before its `Proving shard` 83.6 s of it (43.9 %, over the 621 with such a line)
    a compress proof: 207 permits, held 37.8 s; before its `Proving shard` 4.5 s of it (11.9 %, over the 207 with such a line)
    the set-up of a key: 2 permits, held 0.0 s; before its `Proving shard` 0.0 s of it (0.0 %, over the 0 with such a line)
    from taking a permit to its `Proving shard`: 101.0 s in all, median 0.027 s, largest 0.407 s
    the permit free: 0.4 s before the first permit; 0.5 s of the 2.6 s after the last core shard's permit, when only recursion proofs were left; 8.4 s between
    the 594 tasks of a core shard with both permits, each from its `tracing chunk at clk range`: before the core permit 2,047.5 s in all, median 3.524 s; core permit held 210.8 s in all, median 0.333 s; between the two permits 759.9 s in all, median 1.275 s; normalize permit held 183.7 s in all, median 0.299 s; 7.02 tasks in flight on average
    samples inside that time: 88, with the GPU at 0 % in 3; at those moments the permit was held, before its `Proving shard` in 2; held, after its `Proving shard` in 0; free in 1
```

## Both proofs verified on the laptop, and what the verifiers refuse

`scripts/m12-verify.sh` on the unpacked archive (`RESULTS`), with a clone at the baseline commit (`BASELINE`) for the
proof of the control, which is a proof of the program before M12. No GPU, no weights, no hints, no prover. A refused
case shows that this change was refused, and nothing about changes that were not tried.

```

## Machine, tools, commit; the builds of the two verifiers of this checkout
$ sysctl -n machdep.cpu.brand_string
Apple M4 Pro
$ uname -srm
Darwin 24.6.0 arm64
$ rustc --version
rustc 1.100.0 (0ef1bc386 2026-11-09)
$ git rev-parse HEAD
e501a7dcba105ab9b69ff8fc12c06b19536f5815
$ git -C ~/work/rtxpro-bundle-2026-12-03/baseline rev-parse HEAD
69d6616ee1dc97ba6e3f56a92dd45eb7362d6438
$ env -u PROTOC cargo build --release --locked --manifest-path crates/verifier/Cargo.toml 2>&1 | grep -E '^(warning|error|    Finished)'
    Finished `release` profile [optimized] target(s) in 19.38s
$ env -u PROTOC cargo build --release --locked --manifest-path crates/verifier-gemma3/Cargo.toml 2>&1 | grep -E '^(warning|error|    Finished)'
    Finished `release` profile [optimized] target(s) in 17.37s
$ grep -v '^#' crates/verifier/program.txt crates/verifier-gemma3/program.txt
crates/verifier/program.txt:sp1 6.10.0
crates/verifier/program.txt:circuit v6.1.0
crates/verifier/program.txt:elf_bytes 206464
crates/verifier/program.txt:elf_sha256 7a0edb4884947c4f130abf306d0d6824838587b7113274ca730d7afe5b2b08ae
crates/verifier/program.txt:vkey_hash 1b3de433 0c4a8974 1a2714ae 76958151 184407a5 6a046c0f 638255cf 36dada82
crates/verifier/program.txt:vkey_bytes32 0x00367bc866312a25d0d138a577695815130880f4ba811b03f1c12ae7b6dada82
crates/verifier-gemma3/program.txt:sp1 6.10.0
crates/verifier-gemma3/program.txt:circuit v6.1.0
crates/verifier-gemma3/program.txt:elf_bytes 223344
crates/verifier-gemma3/program.txt:elf_sha256 452ebb60747c0d6c26af8822b7df122c86e9073560834ae8d6f6898621e420db
crates/verifier-gemma3/program.txt:vkey_hash 37fb496d 0bd62cea 40b33ffe 3a8b2e7a 18ab9a58 1579a519 1376d569 18cf61e3
crates/verifier-gemma3/program.txt:vkey_bytes32 0x006ff692da2f58b3aa0599fff3a8b2e7a315734b055e694649bb6ab498cf61e3

## The proofs of the machine's list
m12-smallest gpt2 smallest released work/zkvm-inference/out/m12/gpt2/gpu-smallest-20261203T123900Z.proof 1272703 1341e7efed56eb57c3f6cf4b0c03041da60095ecec7f2f09e13431f4526146fb
control-gpt2 gpt2 16x16 released work/baseline/zkvm-inference/out/m12/gpt2/gpu-16x16-20261203T123922Z.proof 1272787 444c33a4c2bd1f8a2485c0cc341a1f2979fdac34b7fccadac55ba652860459cf

## m12-smallest: gpt2, smallest, the released GPU server
the proof file has the size and the SHA-256 of its line: 1272703 bytes, 1341e7efed56eb57c3f6cf4b0c03041da60095ecec7f2f09e13431f4526146fb
the smallest proof, of a synthetic model: verified on the machine, not here

## control-gpt2: gpt2, 16x16, the released GPU server
the proof file has the size and the SHA-256 of its line: 1272787 bytes, 444c33a4c2bd1f8a2485c0cc341a1f2979fdac34b7fccadac55ba652860459cf
$ (cd BASELINE && scripts/m5-gpu-verify.sh RESULTS/work/baseline/zkvm-inference/out/m12/gpt2/gpu-16x16-20261203T123922Z.proof)
VERIFIED
VERIFIED
REFUSED claim-mode: the proof is about another claim: mode checked, expected plain
REFUSED claim-commitment: the proof is about another claim: another model commitment
REFUSED claim-semantics: the proof is about another claim: another semantics identifier
REFUSED claim-prompt: the proof is about another claim: prompt token 0 is 464, expected 465
REFUSED claim-reply: the proof is about another claim: reply token 15 is 553, expected 554
REFUSED public-values: the public values in the file are not those the proof commits to
REFUSED proof: SP1's verifier rejects the proof: failed to verify proof: invalid shard proof: invalid pcs opening proof: dense pcs verification failed: PCS error: Query failed to verify: root mismatch
REFUSED file: not a proof file: io error: unexpected end of file
REFUSED file: not a proof file: io error: unexpected end of file
REFUSED request: the request file names another model commitment than --commitment
VERIFIER cases=11 faults=0
M5 GPU PROOF VERIFIED, 10 CHANGED CASES REFUSED
$ crates/verifier/target/release/intgpt2-verify --proof RESULTS/work/baseline/zkvm-inference/out/m12/gpt2/gpu-16x16-20261203T123922Z.proof --request tests/requests/gpt2-16x16.txt --commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a --semantics intgpt2-v1
REFUSED program: the proof is about another program: verifying key hash 0x007b46b32debee84d48e2642f29d452132462ef8f89b5af7241da51cacc873b5

M12 PROOFS VERIFIED: 1 proofs of the machine, 11 changed cases refused; 1 smallest proofs of a synthetic model not verified here
```

## GPU-hours

What the rental billed for the card, read from its invoice: one GPU, from the start of the machine to its end,
the set-up and the copies included. `model/rtx_pro_6000.py` reads the last column.

| The rented machine | GPUs | GPU-hours billed |
|---|---|---|
| One RTX PRO 6000 Blackwell Server Edition, 3 Dec 2026, stopped by the gate | 1 | 0.347 |

## The figures derived

`python3 -I model/rtx_pro_6000.py`, on this record:

```
GPT-2 124M on one RTX PRO 6000 Blackwell Server Edition (research/runs/rtx-pro-6000-gpt2.md) and on machine 3 of M12, one L40S (research/runs/M12-full-requests.md)
Times measured, one proof of each run, each verified on its machine; ratios and rates derived.
  the smallest proof (a synthetic model): 2.585 s here, 1.606 s on machine 3: machine 3's time over this card's 0.621
  the control: the program before M12, 16 + 16 tokens: 457.089 s here, 423.634 s on machine 3: machine 3's time over this card's 0.927
      105.150 s per 10^9 PGU here (4,347,023,801 PGU), 97.454 on machine 3
      here: the container used 21.77 CPUs on average of its quota of 34.56, held back in 627 of 4,717 periods
      machine 3: the container used 14.85 CPUs on average of its quota of 40.96, held back in 24 of 4,318 periods
      the proof file: 1,272,787 bytes
      the GPU permit for a core shard (621 here, 621 there): held 218.8 s here, 12.9 s of it before `Proving shard`; 267.3 s and 6.1 s on machine 3: machine 3's over this card's 1.222
      the GPU permit for a normalize proof (621 here, 621 there): held 190.5 s here, 83.6 s of it before `Proving shard`; 124.7 s and 48.4 s on machine 3: machine 3's over this card's 0.655
      the GPU permit for a compress proof (207 here, 207 there): held 37.8 s here, 4.5 s of it before `Proving shard`; 26.0 s and 2.6 s on machine 3: machine 3's over this card's 0.688
  the full request: the program of M12, 512 + 512 tokens: no proof in research/runs/rtx-pro-6000-gpt2.md

Projected, not measured: if every part of a proof gained here what the control's core shards gained (1.222 times), and none more, a proof would take machine 3's time over 1.222: the control 347 s, the full request 2,019 s. The control took 457.089 s.

The multiple of serving cost: the full request proved alone over one reply of 512 + 512 tokens served with
vLLM at full load on the same machine (derived)
  this card: no serving run of this model in the record: no multiple
  machine 3: b = 2.6460e-02 at max_num_seqs 1024
  multiple on machine 3: 2,466.357 s / 2.6460e-02 s = 9.32 x 10^4
  README.md's multiple of GPT-2 124M: 2,484.701 s (M9's proof, the program before M12) / 3.0962e-02 s (research/runs/serving-time.md, another machine) = 8.02 x 10^4: another program, and its proof and serving run were made on two machines

GPU-hours (D-014: no price)
  the control: the program before M12, 16 + 16 tokens: 0.127 GPU-hours of proving (derived)
  billed: One RTX PRO 6000 Blackwell Server Edition, 3 Dec 2026, stopped by the gate: 0.347 GPU-hours (measured, the rental's record)
  billed in all: 0.347 GPU-hours
```
